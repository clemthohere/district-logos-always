# Read-only: FNV-1a 64 of the code windows the mod verifies, plus safety checks
# (no base relocations and no gs: TLS loads inside them).
# usage: python -I windows.py <exe>
import mmap, struct, sys
WINDOWS = [(0x3cb9f3a, 0x3cb9fa4), (0x3cba0aa, 0x3cba0d8), (0x3cba114, 0x3cba196)]
def fnv(b):
    h = 0xcbf29ce484222325
    for x in b:
        h ^= x; h = (h * 0x100000001b3) & 0xffffffffffffffff
    return h
with open(sys.argv[1], 'rb') as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
    pe = struct.unpack_from('<I', m, 0x3C)[0]
    nsec = struct.unpack_from('<H', m, pe + 6)[0]
    opt = struct.unpack_from('<H', m, pe + 20)[0]
    size_of_image = struct.unpack_from('<I', m, pe + 24 + 56)[0]
    reloc_rva, reloc_size = struct.unpack_from('<II', m, pe + 24 + 112 + 5 * 8)
    sh = pe + 24 + opt
    secs = [struct.unpack_from('<IIII', m, sh + i * 40 + 8) for i in range(nsec)]
    def off(rva):
        for vs, va, rs, raw in secs:
            if va <= rva < va + rs:
                return raw + rva - va
        raise SystemExit('rva %x outside raw data' % rva)
    print('SizeOfImage %#x' % size_of_image)
    for lo, hi in WINDOWS:
        b = m[off(lo):off(lo) + (hi - lo)]
        print('window %#x..%#x len %#x fnv1a64 %#018x gs-loads %d' % (lo, hi, hi - lo, fnv(b), b.count(b'\x65\x48\x8b')))
    r, end, hits = off(reloc_rva), off(reloc_rva) + reloc_size, 0
    while r < end:
        page, block = struct.unpack_from('<II', m, r)
        if block < 8: break
        for i in range((block - 8) // 2):
            e = struct.unpack_from('<H', m, r + 8 + 2 * i)[0]
            t, o = e >> 12, e & 0xfff
            if t == 0: continue
            rva = page + o
            for lo, hi in WINDOWS:
                if lo - 8 < rva < hi: hits += 1; print('reloc at %#x type %d' % (rva, t))
        r += block
    print('relocations touching windows:', hits)
