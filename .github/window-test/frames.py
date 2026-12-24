import _posixshmem, mmap, os, struct, sys, time

name, width, height = "videmulator5580", 640, 360
try:
    _posixshmem.shm_unlink(name)
except FileNotFoundError:
    pass
file = _posixshmem.shm_open(name, os.O_CREAT | os.O_RDWR, mode=0o600)
size = 24 + width * height * 4
os.ftruncate(file, size)
memory = mmap.mmap(file, size)
memory[:24] = struct.pack("<IIIIQ", width, height, 60, 0, 0)
time.sleep(float(sys.argv[1]))
for y in range(height):
    row = bytearray()
    for x in range(width):
        if x < 4 or y < 4 or x >= width - 4 or y >= height - 4:
            row += bytes((0, 255, 255, 255))
        elif x < 80 and y < 80:
            row += bytes((0, 0, 255, 255))
        else:
            row += bytes((160, y * 255 // height, x * 255 // width, 255))
    start = 24 + y * width * 4
    memory[start : start + width * 4] = bytes(row)
memory[12:16] = struct.pack("<I", 1)
time.sleep(float(sys.argv[2]))
_posixshmem.shm_unlink(name)
