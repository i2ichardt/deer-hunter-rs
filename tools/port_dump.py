import sys, csv, re, pefile, capstone
ROOT = r"C:\Users\i2ich\OneDrive\Desktop\Deer Hunter\deer-hunter-rs"
pe = pefile.PE(ROOT + r"\orig\game\DEERHUNT.EXE"); img = pe.get_memory_mapped_image()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
rows = {int(r["address"], 16): r for r in csv.DictReader(open(ROOT + r"\config\functions.csv"))}
src = open(ROOT + r"\orig\decomp\deerhunt.c", encoding="utf-8", errors="replace").read()
blocks = {int(m.group(1), 16): m.start() for m in re.finditer(r"// ======== \S+ @ 0x([0-9a-f]+)", src)}
starts = sorted(blocks.values()) + [len(src)]
def c_of(a):
    i = blocks.get(a)
    if i is None: return "(no decomp)"
    j = starts[starts.index(i) + 1]
    return src[i:j].strip()
def asm_of(a, n):
    off = a - 0x400000
    return "\n".join(f"  {i.address:x}: {i.mnemonic} {i.op_str}" for i in md.disasm(img[off:off + n], a))
for x in sys.argv[1:]:
    a = int(x, 16); r = rows[a]; n = int(r["size"])
    print(f"### {a:#x} size {n} {r['status']} {r['name']}")
    print(asm_of(a, n)); print(c_of(a)); print()
