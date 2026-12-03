# Génère gen/paquet.apkg : paquet Anki synthétique (SQLite `collection.anki21` dans un zip), pour
# le banc p3.mjs (import .apkg du lecteur SQLite pur Rust de nb-ntb). Aucun fichier tiers.
import os, sqlite3, tempfile, zipfile
db = os.path.join(tempfile.mkdtemp(), "collection.anki21")
c = sqlite3.connect(db)
c.execute("CREATE TABLE col (id integer primary key, crt integer not null)")
c.execute("CREATE TABLE notes (id integer primary key, guid text not null, mid integer not null, mod integer not null, usn integer not null, tags text not null, flds text not null, sfld integer not null, csum integer not null, flags integer not null, data text not null)")
cards = [("Capitale de la <b>France</b>", "Paris"), ("{{c1::Berlin}} est en Allemagne", ""), ("Fleuve de Lyon", "Rhône et Saône"), ("Long " + "é" * 3000, "verso long")]
for i, (f, b) in enumerate(cards * 25):
    c.execute("INSERT INTO notes VALUES (?,?,1,0,-1,'',?,0,0,0,'')", (1600000000000 + i, "g%d" % i, f + "\x1f" + b))
c.commit(); c.close()
here = os.path.dirname(os.path.abspath(__file__))
with zipfile.ZipFile(os.path.join(here, "paquet.apkg"), "w", zipfile.ZIP_DEFLATED) as z:
    z.write(db, "collection.anki21")
    z.writestr("media", "{}")
