//! Minimal DEX (Dalvik Executable, format 035) writer, in Rust.
//!
//! Dowze Note's Android shell is 100 % Rust: no Java or Kotlin source is written by us. A few Android
//! entry points can only be reached through a class declared in the APK (the activity that must
//! receive `onActivityResult`, a foreground `Service`, a `ContentProvider` for the share sheet,
//! a `Runnable` to post work on the UI thread). Their bodies are all `native` methods implemented
//! in Rust and registered with `RegisterNatives`; the only bytecode needed is a constructor that
//! calls `super.<init>()`, a static initializer that calls `System.loadLibrary`, and a trivial
//! `return true`. This crate emits that bytecode directly, from Rust data structures, into a
//! valid `classes.dex` (verified with `dexdump` and on ART).
//!
//! Supported: classes with a superclass, interfaces, instance fields, direct and virtual methods,
//! native methods, and a handful of instructions ([`Insn`]). Not supported (not needed):
//! annotations, debug info, try/catch, static values, arrays of primitive constants.

use std::collections::{BTreeMap, BTreeSet};

/// Access flags (subset).
pub mod acc {
    pub const PUBLIC: u32 = 0x1;
    pub const PRIVATE: u32 = 0x2;
    pub const PROTECTED: u32 = 0x4;
    pub const STATIC: u32 = 0x8;
    pub const FINAL: u32 = 0x10;
    pub const NATIVE: u32 = 0x100;
    pub const ABSTRACT: u32 = 0x400;
    pub const CONSTRUCTOR: u32 = 0x10000;
}

/// Reference to a method of any class (`Lpkg/Cls;`, name, return type, parameter types).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MethodRef {
    pub class: String,
    pub name: String,
    pub ret: String,
    pub params: Vec<String>,
}

impl MethodRef {
    pub fn new(class: &str, name: &str, ret: &str, params: &[&str]) -> Self {
        Self { class: class.into(), name: name.into(), ret: ret.into(), params: params.iter().map(|s| s.to_string()).collect() }
    }
}

/// Reference to a field (`Lpkg/Cls;`, name, type).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldRef {
    pub class: String,
    pub name: String,
    pub ty: String,
}

impl FieldRef {
    pub fn new(class: &str, name: &str, ty: &str) -> Self {
        Self { class: class.into(), name: name.into(), ty: ty.into() }
    }
}

/// Instructions (Dalvik bytecode subset).
#[derive(Clone, Debug, PartialEq)]
pub enum Insn {
    /// `return-void`
    ReturnVoid,
    /// `return vAA`
    Return(u8),
    /// `const/4 vA, #+B` (−8..7)
    Const4(u8, i8),
    /// `const-string vAA, string@BBBB`
    ConstString(u8, String),
    /// `invoke-direct {regs}, meth` (≤ 5 registers)
    InvokeDirect(MethodRef, Vec<u8>),
    /// `invoke-static {regs}, meth` (≤ 5 registers)
    InvokeStatic(MethodRef, Vec<u8>),
    /// `invoke-virtual {regs}, meth` (≤ 5 registers)
    InvokeVirtual(MethodRef, Vec<u8>),
    /// `iput-wide vA, vB, field` (value pair vA/vA+1 into object vB)
    IputWide(u8, u8, FieldRef),
    /// `iget-wide vA, vB, field`
    IgetWide(u8, u8, FieldRef),
}

/// Method body.
#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub registers: u16,
    pub ins: u16,
    pub outs: u16,
    pub insns: Vec<Insn>,
}

/// A method declared by a class.
#[derive(Clone, Debug, PartialEq)]
pub struct MethodDef {
    pub name: String,
    pub ret: String,
    pub params: Vec<String>,
    pub flags: u32,
    /// `None` for native and abstract methods.
    pub code: Option<Code>,
}

impl MethodDef {
    /// `public native` method.
    pub fn native(name: &str, ret: &str, params: &[&str]) -> Self {
        Self { name: name.into(), ret: ret.into(), params: params.iter().map(|s| s.to_string()).collect(), flags: acc::PUBLIC | acc::NATIVE, code: None }
    }

    fn is_direct(&self) -> bool {
        self.flags & (acc::STATIC | acc::PRIVATE | acc::CONSTRUCTOR) != 0
    }
}

/// An instance field declared by a class.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDef {
    pub name: String,
    pub ty: String,
    pub flags: u32,
}

/// A class to emit.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassDef {
    /// Descriptor, e.g. `Ldev/dowzenote/android/DowzeNoteActivity;`.
    pub name: String,
    pub superclass: String,
    pub interfaces: Vec<String>,
    pub flags: u32,
    pub fields: Vec<FieldDef>,
    pub methods: Vec<MethodDef>,
}

impl ClassDef {
    pub fn new(name: &str, superclass: &str) -> Self {
        Self { name: name.into(), superclass: superclass.into(), interfaces: Vec::new(), flags: acc::PUBLIC, fields: Vec::new(), methods: Vec::new() }
    }

    /// `public <init>()V { super.<init>(); }`
    pub fn default_constructor(mut self) -> Self {
        let sup = MethodRef::new(&self.superclass, "<init>", "V", &[]);
        self.methods.push(MethodDef {
            name: "<init>".into(),
            ret: "V".into(),
            params: vec![],
            flags: acc::PUBLIC | acc::CONSTRUCTOR,
            code: Some(Code { registers: 1, ins: 1, outs: 1, insns: vec![Insn::InvokeDirect(sup, vec![0]), Insn::ReturnVoid] }),
        });
        self
    }

    /// `static { System.loadLibrary(lib); }`
    pub fn load_library(mut self, lib: &str) -> Self {
        let load = MethodRef::new("Ljava/lang/System;", "loadLibrary", "V", &["Ljava/lang/String;"]);
        self.methods.push(MethodDef {
            name: "<clinit>".into(),
            ret: "V".into(),
            params: vec![],
            flags: acc::STATIC | acc::CONSTRUCTOR,
            code: Some(Code { registers: 1, ins: 0, outs: 1, insns: vec![Insn::ConstString(0, lib.into()), Insn::InvokeStatic(load, vec![0]), Insn::ReturnVoid] }),
        });
        self
    }

    pub fn method(mut self, m: MethodDef) -> Self {
        self.methods.push(m);
        self
    }

    pub fn interface(mut self, i: &str) -> Self {
        self.interfaces.push(i.into());
        self
    }

    pub fn field(mut self, name: &str, ty: &str) -> Self {
        self.fields.push(FieldDef { name: name.into(), ty: ty.into(), flags: acc::PRIVATE | acc::FINAL });
        self
    }
}

/// Errors in the class definitions.
#[derive(Debug, PartialEq, Eq)]
pub enum DexError {
    TooManyArgs(String),
    BadDescriptor(String),
    Index(&'static str),
}

impl std::fmt::Display for DexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for DexError {}

fn shorty_char(desc: &str) -> Result<char, DexError> {
    match desc.as_bytes().first() {
        Some(b'L') | Some(b'[') => Ok('L'),
        Some(&c) if b"VZBSCIJFD".contains(&c) && desc.len() == 1 => Ok(c as char),
        _ => Err(DexError::BadDescriptor(desc.into())),
    }
}

fn shorty(ret: &str, params: &[String]) -> Result<String, DexError> {
    let mut s = String::new();
    s.push(shorty_char(ret)?);
    for p in params {
        s.push(shorty_char(p)?);
    }
    Ok(s)
}

/// Prototype key: (return type, parameter types).
type Proto = (String, Vec<String>);

/// Compare strings as the DEX format requires (UTF-16 code units).
fn utf16_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

fn uleb(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let byte = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

/// Modified UTF-8 (CESU-8 with encoded NUL), as DEX string data requires.
fn mutf8(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for u in s.encode_utf16() {
        match u {
            0x0001..=0x007f => out.push(u as u8),
            0x0000 | 0x0080..=0x07ff => {
                out.push((0xc0 | ((u >> 6) & 0x1f)) as u8);
                out.push((0x80 | (u & 0x3f)) as u8);
            }
            _ => {
                out.push((0xe0 | ((u >> 12) & 0x0f)) as u8);
                out.push((0x80 | ((u >> 6) & 0x3f)) as u8);
                out.push((0x80 | (u & 0x3f)) as u8);
            }
        }
    }
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk {
            a += x as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

fn align4(out: &mut Vec<u8>) {
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn set_u32(out: &mut [u8], at: usize, v: u32) {
    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// All constants referenced by the classes, sorted and indexed as the format requires.
struct Pools {
    strings: Vec<String>,
    string_idx: BTreeMap<String, u32>,
    types: Vec<String>,
    type_idx: BTreeMap<String, u32>,
    protos: Vec<Proto>,
    proto_idx: BTreeMap<Proto, u32>,
    fields: Vec<FieldRef>,
    field_idx: BTreeMap<FieldRef, u32>,
    methods: Vec<MethodRef>,
    method_idx: BTreeMap<MethodRef, u32>,
}

impl Pools {
    fn build(classes: &[ClassDef]) -> Result<Self, DexError> {
        let mut strings = BTreeSet::new();
        let mut types = BTreeSet::new();
        let mut protos = BTreeSet::new();
        let mut fields = BTreeSet::new();
        let mut methods = BTreeSet::new();
        let mut add_method = |m: MethodRef, strings: &mut BTreeSet<String>, types: &mut BTreeSet<String>, protos: &mut BTreeSet<Proto>| -> Result<(), DexError> {
            strings.insert(m.name.clone());
            strings.insert(shorty(&m.ret, &m.params)?);
            types.insert(m.class.clone());
            types.insert(m.ret.clone());
            for p in &m.params {
                types.insert(p.clone());
            }
            protos.insert((m.ret.clone(), m.params.clone()));
            methods.insert(m);
            Ok(())
        };
        for c in classes {
            types.insert(c.name.clone());
            types.insert(c.superclass.clone());
            for i in &c.interfaces {
                types.insert(i.clone());
            }
            for f in &c.fields {
                strings.insert(f.name.clone());
                types.insert(f.ty.clone());
                fields.insert(FieldRef::new(&c.name, &f.name, &f.ty));
            }
            for m in &c.methods {
                add_method(MethodRef { class: c.name.clone(), name: m.name.clone(), ret: m.ret.clone(), params: m.params.clone() }, &mut strings, &mut types, &mut protos)?;
                if let Some(code) = &m.code {
                    for i in &code.insns {
                        match i {
                            Insn::ConstString(_, s) => {
                                strings.insert(s.clone());
                            }
                            Insn::InvokeDirect(r, a) | Insn::InvokeStatic(r, a) | Insn::InvokeVirtual(r, a) => {
                                if a.len() > 5 {
                                    return Err(DexError::TooManyArgs(r.name.clone()));
                                }
                                add_method(r.clone(), &mut strings, &mut types, &mut protos)?;
                            }
                            Insn::IputWide(_, _, f) | Insn::IgetWide(_, _, f) => {
                                strings.insert(f.name.clone());
                                types.insert(f.class.clone());
                                types.insert(f.ty.clone());
                                fields.insert(f.clone());
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        for t in &types {
            shorty_char(t)?;
            strings.insert(t.clone());
        }
        let mut strings: Vec<String> = strings.into_iter().collect();
        strings.sort_by(|a, b| utf16_cmp(a, b));
        let string_idx: BTreeMap<String, u32> = strings.iter().enumerate().map(|(i, s)| (s.clone(), i as u32)).collect();
        let mut types: Vec<String> = types.into_iter().collect();
        types.sort_by_key(|t| string_idx[t]);
        let type_idx: BTreeMap<String, u32> = types.iter().enumerate().map(|(i, s)| (s.clone(), i as u32)).collect();
        let mut protos: Vec<Proto> = protos.into_iter().collect();
        protos.sort_by(|a, b| {
            let ka = (type_idx[&a.0], a.1.iter().map(|p| type_idx[p]).collect::<Vec<_>>());
            let kb = (type_idx[&b.0], b.1.iter().map(|p| type_idx[p]).collect::<Vec<_>>());
            ka.cmp(&kb)
        });
        let proto_idx: BTreeMap<Proto, u32> = protos.iter().enumerate().map(|(i, p)| (p.clone(), i as u32)).collect();
        let mut fields: Vec<FieldRef> = fields.into_iter().collect();
        fields.sort_by_key(|f| (type_idx[&f.class], string_idx[&f.name], type_idx[&f.ty]));
        let field_idx: BTreeMap<FieldRef, u32> = fields.iter().enumerate().map(|(i, f)| (f.clone(), i as u32)).collect();
        let mut methods: Vec<MethodRef> = methods.into_iter().collect();
        methods.sort_by_key(|m| (type_idx[&m.class], string_idx[&m.name], proto_idx[&(m.ret.clone(), m.params.clone())]));
        let method_idx: BTreeMap<MethodRef, u32> = methods.iter().enumerate().map(|(i, m)| (m.clone(), i as u32)).collect();
        if types.len() > 0xffff || methods.len() > 0xffff || fields.len() > 0xffff || protos.len() > 0xffff || strings.len() > 0xffff {
            return Err(DexError::Index("pool too large for 16-bit indices"));
        }
        Ok(Self { strings, string_idx, types, type_idx, protos, proto_idx, fields, field_idx, methods, method_idx })
    }
}

fn encode_insns(p: &Pools, insns: &[Insn]) -> Vec<u16> {
    let mut out = Vec::new();
    let invoke = |out: &mut Vec<u16>, op: u16, r: &MethodRef, args: &[u8]| {
        let n = args.len() as u16;
        let reg = |i: usize| args.get(i).copied().unwrap_or(0) as u16 & 0xf;
        // A|G|op BBBB F|E|D|C
        out.push((n << 12) | (reg(4) << 8) | op);
        out.push(p.method_idx[r] as u16);
        out.push((reg(3) << 12) | (reg(2) << 8) | (reg(1) << 4) | reg(0));
    };
    for i in insns {
        match i {
            Insn::ReturnVoid => out.push(0x000e),
            Insn::Return(r) => out.push(((*r as u16) << 8) | 0x0f),
            Insn::Const4(r, v) => out.push((((*v as u16) & 0xf) << 12) | (((*r as u16) & 0xf) << 8) | 0x12),
            Insn::ConstString(r, s) => {
                out.push(((*r as u16) << 8) | 0x1a);
                out.push(p.string_idx[s] as u16);
            }
            Insn::InvokeVirtual(m, a) => invoke(&mut out, 0x6e, m, a),
            Insn::InvokeDirect(m, a) => invoke(&mut out, 0x70, m, a),
            Insn::InvokeStatic(m, a) => invoke(&mut out, 0x71, m, a),
            Insn::IgetWide(a, b, f) => {
                out.push((((*b as u16) & 0xf) << 12) | (((*a as u16) & 0xf) << 8) | 0x53);
                out.push(p.field_idx[f] as u16);
            }
            Insn::IputWide(a, b, f) => {
                out.push((((*b as u16) & 0xf) << 12) | (((*a as u16) & 0xf) << 8) | 0x5a);
                out.push(p.field_idx[f] as u16);
            }
        }
    }
    out
}

/// Map item types.
mod map {
    pub const HEADER: u16 = 0x0000;
    pub const STRING_ID: u16 = 0x0001;
    pub const TYPE_ID: u16 = 0x0002;
    pub const PROTO_ID: u16 = 0x0003;
    pub const FIELD_ID: u16 = 0x0004;
    pub const METHOD_ID: u16 = 0x0005;
    pub const CLASS_DEF: u16 = 0x0006;
    pub const MAP_LIST: u16 = 0x1000;
    pub const TYPE_LIST: u16 = 0x1001;
    pub const CLASS_DATA: u16 = 0x2000;
    pub const CODE: u16 = 0x2001;
    pub const STRING_DATA: u16 = 0x2002;
}

const NO_INDEX: u32 = 0xffff_ffff;
const HEADER_SIZE: usize = 0x70;

/// Serialises the classes into a `classes.dex` image.
pub fn write_dex(classes: &[ClassDef]) -> Result<Vec<u8>, DexError> {
    let p = Pools::build(classes)?;
    let n_str = p.strings.len();
    let n_ty = p.types.len();
    let n_pr = p.protos.len();
    let n_fi = p.fields.len();
    let n_me = p.methods.len();
    let n_cl = classes.len();

    let string_ids_off = HEADER_SIZE;
    let type_ids_off = string_ids_off + 4 * n_str;
    let proto_ids_off = type_ids_off + 4 * n_ty;
    let field_ids_off = proto_ids_off + 12 * n_pr;
    let method_ids_off = field_ids_off + 8 * n_fi;
    let class_defs_off = method_ids_off + 8 * n_me;
    let data_off = class_defs_off + 32 * n_cl;

    let mut out = vec![0u8; data_off];
    let mut maps: Vec<(u16, u32, u32)> = vec![(map::HEADER, 1, 0)];

    // --- type lists (parameters, interfaces), deduplicated.
    let mut type_lists: BTreeMap<Vec<u32>, u32> = BTreeMap::new();
    let mut lists: Vec<Vec<u32>> = p.protos.iter().filter(|pr| !pr.1.is_empty()).map(|pr| pr.1.iter().map(|t| p.type_idx[t]).collect()).collect();
    for c in classes.iter().filter(|c| !c.interfaces.is_empty()) {
        lists.push(c.interfaces.iter().map(|t| p.type_idx[t]).collect());
    }
    let tl_start = out.len();
    let mut n_tl = 0;
    for l in lists {
        if type_lists.contains_key(&l) {
            continue;
        }
        align4(&mut out);
        type_lists.insert(l.clone(), out.len() as u32);
        put_u32(&mut out, l.len() as u32);
        for t in &l {
            put_u16(&mut out, *t as u16);
        }
        n_tl += 1;
    }
    if n_tl > 0 {
        maps.push((map::TYPE_LIST, n_tl, type_lists.values().min().copied().unwrap_or(tl_start as u32)));
    }

    // --- code items.
    align4(&mut out);
    let mut code_offs: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    let mut n_code = 0;
    let code_start = out.len() as u32;
    for (ci, c) in classes.iter().enumerate() {
        for (mi, m) in c.methods.iter().enumerate() {
            if let Some(code) = &m.code {
                align4(&mut out);
                code_offs.insert((ci, mi), out.len() as u32);
                let insns = encode_insns(&p, &code.insns);
                put_u16(&mut out, code.registers);
                put_u16(&mut out, code.ins);
                put_u16(&mut out, code.outs);
                put_u16(&mut out, 0); // tries
                put_u32(&mut out, 0); // debug info
                put_u32(&mut out, insns.len() as u32);
                for w in insns {
                    put_u16(&mut out, w);
                }
                n_code += 1;
            }
        }
    }
    if n_code > 0 {
        maps.push((map::CODE, n_code, code_start));
    }

    // --- string data.
    let sd_start = out.len() as u32;
    let mut string_data_offs = Vec::with_capacity(n_str);
    for s in &p.strings {
        string_data_offs.push(out.len() as u32);
        uleb(&mut out, s.encode_utf16().count() as u32);
        out.extend_from_slice(&mutf8(s));
        out.push(0);
    }
    maps.push((map::STRING_DATA, n_str as u32, sd_start));

    // --- class data.
    let cd_start = out.len() as u32;
    let mut class_data_offs = Vec::with_capacity(n_cl);
    for (ci, c) in classes.iter().enumerate() {
        class_data_offs.push(out.len() as u32);
        let mut fields: Vec<(u32, u32)> = c.fields.iter().map(|f| (p.field_idx[&FieldRef::new(&c.name, &f.name, &f.ty)], f.flags)).collect();
        fields.sort();
        let mut direct = Vec::new();
        let mut virt = Vec::new();
        for (mi, m) in c.methods.iter().enumerate() {
            let idx = p.method_idx[&MethodRef { class: c.name.clone(), name: m.name.clone(), ret: m.ret.clone(), params: m.params.clone() }];
            let off = code_offs.get(&(ci, mi)).copied().unwrap_or(0);
            if m.is_direct() {
                direct.push((idx, m.flags, off));
            } else {
                virt.push((idx, m.flags, off));
            }
        }
        direct.sort();
        virt.sort();
        uleb(&mut out, 0); // static fields
        uleb(&mut out, fields.len() as u32);
        uleb(&mut out, direct.len() as u32);
        uleb(&mut out, virt.len() as u32);
        let mut prev = 0;
        for (i, (idx, fl)) in fields.iter().enumerate() {
            uleb(&mut out, if i == 0 { *idx } else { idx - prev });
            uleb(&mut out, *fl);
            prev = *idx;
        }
        for list in [&direct, &virt] {
            let mut prev = 0;
            for (i, (idx, fl, off)) in list.iter().enumerate() {
                uleb(&mut out, if i == 0 { *idx } else { idx - prev });
                uleb(&mut out, *fl);
                uleb(&mut out, *off);
                prev = *idx;
            }
        }
    }
    maps.push((map::CLASS_DATA, n_cl as u32, cd_start));

    // --- map list.
    align4(&mut out);
    let map_off = out.len() as u32;
    if n_str > 0 {
        maps.push((map::STRING_ID, n_str as u32, string_ids_off as u32));
    }
    if n_ty > 0 {
        maps.push((map::TYPE_ID, n_ty as u32, type_ids_off as u32));
    }
    if n_pr > 0 {
        maps.push((map::PROTO_ID, n_pr as u32, proto_ids_off as u32));
    }
    if n_fi > 0 {
        maps.push((map::FIELD_ID, n_fi as u32, field_ids_off as u32));
    }
    if n_me > 0 {
        maps.push((map::METHOD_ID, n_me as u32, method_ids_off as u32));
    }
    if n_cl > 0 {
        maps.push((map::CLASS_DEF, n_cl as u32, class_defs_off as u32));
    }
    maps.push((map::MAP_LIST, 1, map_off));
    maps.sort_by_key(|m| m.2);
    put_u32(&mut out, maps.len() as u32);
    for (ty, size, off) in &maps {
        put_u16(&mut out, *ty);
        put_u16(&mut out, 0);
        put_u32(&mut out, *size);
        put_u32(&mut out, *off);
    }
    align4(&mut out);
    let file_size = out.len();

    // --- id sections.
    for (i, off) in string_data_offs.iter().enumerate() {
        set_u32(&mut out, string_ids_off + 4 * i, *off);
    }
    for (i, t) in p.types.iter().enumerate() {
        set_u32(&mut out, type_ids_off + 4 * i, p.string_idx[t]);
    }
    for (i, (ret, params)) in p.protos.iter().enumerate() {
        let at = proto_ids_off + 12 * i;
        set_u32(&mut out, at, p.string_idx[&shorty(ret, params)?]);
        set_u32(&mut out, at + 4, p.type_idx[ret]);
        let pl = if params.is_empty() { 0 } else { type_lists[&params.iter().map(|t| p.type_idx[t]).collect::<Vec<_>>()] };
        set_u32(&mut out, at + 8, pl);
    }
    for (i, f) in p.fields.iter().enumerate() {
        let at = field_ids_off + 8 * i;
        out[at..at + 2].copy_from_slice(&(p.type_idx[&f.class] as u16).to_le_bytes());
        out[at + 2..at + 4].copy_from_slice(&(p.type_idx[&f.ty] as u16).to_le_bytes());
        set_u32(&mut out, at + 4, p.string_idx[&f.name]);
    }
    for (i, m) in p.methods.iter().enumerate() {
        let at = method_ids_off + 8 * i;
        out[at..at + 2].copy_from_slice(&(p.type_idx[&m.class] as u16).to_le_bytes());
        out[at + 2..at + 4].copy_from_slice(&(p.proto_idx[&(m.ret.clone(), m.params.clone())] as u16).to_le_bytes());
        set_u32(&mut out, at + 4, p.string_idx[&m.name]);
    }
    for (i, c) in classes.iter().enumerate() {
        let at = class_defs_off + 32 * i;
        set_u32(&mut out, at, p.type_idx[&c.name]);
        set_u32(&mut out, at + 4, c.flags);
        set_u32(&mut out, at + 8, p.type_idx[&c.superclass]);
        let il = if c.interfaces.is_empty() { 0 } else { type_lists[&c.interfaces.iter().map(|t| p.type_idx[t]).collect::<Vec<_>>()] };
        set_u32(&mut out, at + 12, il);
        set_u32(&mut out, at + 16, NO_INDEX); // source file
        set_u32(&mut out, at + 20, 0); // annotations
        set_u32(&mut out, at + 24, class_data_offs[i]);
        set_u32(&mut out, at + 28, 0); // static values
    }

    // --- header.
    out[0..8].copy_from_slice(b"dex\n035\0");
    set_u32(&mut out, 32, file_size as u32);
    set_u32(&mut out, 36, HEADER_SIZE as u32);
    set_u32(&mut out, 40, 0x1234_5678);
    set_u32(&mut out, 44, 0); // link size
    set_u32(&mut out, 48, 0); // link off
    set_u32(&mut out, 52, map_off);
    let sec = |n: usize, off: usize| if n == 0 { (0u32, 0u32) } else { (n as u32, off as u32) };
    for (i, (n, off)) in [sec(n_str, string_ids_off), sec(n_ty, type_ids_off), sec(n_pr, proto_ids_off), sec(n_fi, field_ids_off), sec(n_me, method_ids_off), sec(n_cl, class_defs_off)].into_iter().enumerate() {
        set_u32(&mut out, 56 + 8 * i, n);
        set_u32(&mut out, 60 + 8 * i, off);
    }
    set_u32(&mut out, 104, (file_size - data_off) as u32);
    set_u32(&mut out, 108, data_off as u32);
    use sha1::Digest;
    let sig = sha1::Sha1::digest(&out[32..]);
    out[12..32].copy_from_slice(&sig);
    let sum = adler32(&out[12..]);
    set_u32(&mut out, 8, sum);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<ClassDef> {
        vec![
            ClassDef::new("Lt/A;", "Landroid/app/Service;")
                .load_library("x")
                .default_constructor()
                .method(MethodDef::native("onBind", "Landroid/os/IBinder;", &["Landroid/content/Intent;"])),
            ClassDef::new("Lt/R;", "Ljava/lang/Object;").interface("Ljava/lang/Runnable;").field("handle", "J").method(MethodDef {
                name: "<init>".into(),
                ret: "V".into(),
                params: vec!["J".into()],
                flags: acc::PUBLIC | acc::CONSTRUCTOR,
                code: Some(Code {
                    registers: 3,
                    ins: 3,
                    outs: 1,
                    insns: vec![
                        Insn::InvokeDirect(MethodRef::new("Ljava/lang/Object;", "<init>", "V", &[]), vec![0]),
                        Insn::IputWide(1, 0, FieldRef::new("Lt/R;", "handle", "J")),
                        Insn::ReturnVoid,
                    ],
                }),
            }),
        ]
    }

    #[test]
    fn header_is_consistent() {
        let d = write_dex(&sample()).unwrap();
        assert_eq!(&d[0..8], b"dex\n035\0");
        assert_eq!(u32::from_le_bytes(d[32..36].try_into().unwrap()) as usize, d.len());
        assert_eq!(adler32(&d[12..]), u32::from_le_bytes(d[8..12].try_into().unwrap()));
        assert_eq!(d.len() % 4, 0);
    }

    #[test]
    fn uleb_and_mutf8() {
        let mut v = Vec::new();
        uleb(&mut v, 0x10000);
        assert_eq!(v, [0x80, 0x80, 0x04]);
        assert_eq!(mutf8("a\u{0}é"), [b'a', 0xc0, 0x80, 0xc3, 0xa9]);
    }

    #[test]
    fn strings_sorted_by_utf16() {
        let p = Pools::build(&sample()).unwrap();
        let mut s = p.strings.clone();
        s.sort_by(|a, b| utf16_cmp(a, b));
        assert_eq!(s, p.strings);
        assert!(p.strings.contains(&"VJ".to_string()));
    }

    /// Structural check by the SDK's `dexdump` when `ANDROID_HOME` points to an SDK.
    #[test]
    fn dexdump_accepts_output() {
        let Some(home) = std::env::var_os("ANDROID_HOME") else { return };
        let bt = std::path::Path::new(&home).join("build-tools");
        let Some(dexdump) = std::fs::read_dir(&bt).ok().and_then(|r| r.filter_map(|e| e.ok()).map(|e| e.path().join("dexdump")).filter(|p| p.exists()).max()) else { return };
        let dir = std::env::temp_dir().join(format!("dexgen-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("classes.dex");
        std::fs::write(&f, write_dex(&sample()).unwrap()).unwrap();
        let o = std::process::Command::new(dexdump).arg("-d").arg(&f).output().unwrap();
        let text = String::from_utf8_lossy(&o.stdout);
        assert!(o.status.success(), "{}{}", text, String::from_utf8_lossy(&o.stderr));
        assert!(text.contains("Lt/R;"), "{text}");
        assert!(text.contains("invoke-direct"), "{text}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
