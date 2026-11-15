"""Conversion PP-OCRv5 (poids officiels PaddlePaddle) -> ONNX, puis comparaison numérique avec
les fichiers tiers (monkt/paddleocr-onnx). Usage : python convert.py <scratch> <engine/models>"""
import hashlib, json, os, subprocess, sys
import numpy as np
import onnxruntime as ort
import yaml

scratch, models = sys.argv[1], sys.argv[2]
paddle_dir = os.path.join(scratch, "conv", "paddle")
out_dir = os.path.join(scratch, "conv", "out")
os.makedirs(out_dir, exist_ok=True)
p2o = os.path.join(scratch, "conv", "venv", "bin", "paddle2onnx")
third = os.path.join(models, "ppocrv5-monkt")  # facultatif : fichiers tiers pour comparaison
jobs = [
    ("PP-OCRv3_mobile_det", "det.onnx", "detection/v3/det.onnx", (1, 3, 640, 640)),
    ("PP-OCRv5_server_det", "det.onnx", "detection/v5/det.onnx", (1, 3, 640, 640)),
    ("PP-OCRv5_mobile_det", "det.onnx", "-", (1, 3, 640, 640)),
    ("latin_PP-OCRv5_mobile_rec", "rec.onnx", "languages/latin/rec.onnx", (1, 3, 48, 320)),
    ("eslav_PP-OCRv5_mobile_rec", "rec.onnx", "languages/eslav/rec.onnx", (1, 3, 48, 320)),
    ("en_PP-OCRv5_mobile_rec", "rec.onnx", "languages/english/rec.onnx", (1, 3, 48, 320)),
    ("PP-LCNet_x1_0_doc_ori", "doc_ori.onnx", "preprocessing/doc-orientation/PP-LCNet_x1_0_doc_ori.onnx", (1, 3, 224, 224)),
]
report = {}
rng = np.random.default_rng(1234)
for name, file, theirs, shape in jobs:
    src = os.path.join(paddle_dir, name)
    dst_dir = os.path.join(out_dir, name)
    os.makedirs(dst_dir, exist_ok=True)
    dst = os.path.join(dst_dir, file)
    subprocess.run([p2o, "--model_dir", src, "--model_filename", "inference.json", "--params_filename", "inference.pdiparams",
                    "--save_file", dst, "--opset_version", "11", "--enable_onnx_checker", "True"], check=True,
                   stdout=subprocess.DEVNULL)
    entry = {"bytes": os.path.getsize(dst), "sha256": hashlib.sha256(open(dst, "rb").read()).hexdigest()}
    # Dictionnaire de caractères (reconnaissance) : tiré de inference.yml officiel.
    y = yaml.safe_load(open(os.path.join(src, "inference.yml"), encoding="utf-8"))
    chars = ((y.get("PostProcess") or {}).get("character_dict"))
    if chars:
        dpath = os.path.join(dst_dir, "dict.txt")
        with open(dpath, "w", encoding="utf-8") as f:
            f.write("\n".join(str(c) for c in chars) + "\n")
        entry["dict_sha256"] = hashlib.sha256(open(dpath, "rb").read()).hexdigest()
        tdict = os.path.join(os.path.dirname(os.path.join(third, theirs)), "dict.txt")
        if os.path.exists(tdict):
            mine = [str(c) for c in chars]
            other = open(tdict, encoding="utf-8").read().splitlines()
            entry["dict_identical_to_third_party"] = mine == other
    # Comparaisons numériques sur trois entrées pseudo-aléatoires et une image presque blanche :
    # (1) ONNX converti ↔ inférence Paddle officielle (fidélité de la conversion) ;
    # (2) ONNX converti ↔ fichier tiers (même modèle ?).
    import paddle.inference as pi
    cfg = pi.Config(os.path.join(src, "inference.json"), os.path.join(src, "inference.pdiparams"))
    cfg.disable_gpu()
    cfg.switch_ir_optim(False)
    pred = pi.create_predictor(cfg)
    a = ort.InferenceSession(dst, providers=["CPUExecutionProvider"])
    tp = os.path.join(third, theirs)
    b = ort.InferenceSession(tp, providers=["CPUExecutionProvider"]) if os.path.exists(tp) else None
    d_paddle, d_third, same_shape = [], [], True
    for i in range(4):
        x = rng.uniform(-1, 1, size=shape).astype(np.float32) if i < 3 else np.full(shape, 0.95, np.float32)
        ya = a.run(None, {a.get_inputs()[0].name: x})[0]
        h = pred.get_input_handle(pred.get_input_names()[0])
        h.reshape(list(x.shape))
        h.copy_from_cpu(x)
        pred.run()
        yp = pred.get_output_handle(pred.get_output_names()[0]).copy_to_cpu()
        d_paddle.append(float(np.max(np.abs(ya - yp))))
        if b is not None:
            yb = b.run(None, {b.get_inputs()[0].name: x})[0]
            if yb.shape == ya.shape:
                d_third.append(float(np.max(np.abs(ya - yb))))
            else:
                same_shape = False
                entry["third_party_output_shape"] = list(yb.shape)
    entry["max_abs_diff_vs_paddle"] = max(d_paddle)
    entry["output_shape"] = list(ya.shape)
    if b is not None:
        entry["max_abs_diff_vs_third_party"] = max(d_third) if same_shape else None
    report[name] = entry
    print(name, json.dumps(entry))
json.dump(report, open(os.path.join(out_dir, "report.json"), "w"), indent=2)
