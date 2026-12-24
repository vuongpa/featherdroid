import _posixshmem, mmap, os, struct

for name in ("videmulator5580", "/videmulator5580"):
    try:
        file = _posixshmem.shm_open(name, os.O_RDONLY, mode=0o600)
    except OSError as error:
        print(f"probe {name!r}: {error.strerror}")
        continue
    size = os.fstat(file).st_size
    memory = mmap.mmap(file, size, mmap.MAP_SHARED, mmap.PROT_READ)
    width, height, fps, counter, stamp = struct.unpack("<IIIIQ", memory[:24])
    end = min(size, 24 + width * height * 4)
    lit = sum(1 for at in range(24, end - 3, 404) if any(memory[at : at + 3]))
    print(f"probe {name!r}: size={size} width={width} height={height} fps={fps} counter={counter} stamp={stamp} lit={lit}")
    memory.close()
    os.close(file)
