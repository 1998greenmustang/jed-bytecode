import time

start = time.perf_counter()
n = 1000
x = 42
lst = []
for _ in range(n):
    x = (x * 1103515245 + 12345) % 2147483648
    lst.append(x)

for i in range(0, n - 1):
    for j in range(0, n - 1 - i):
        a = lst[j]
        b = lst[j + 1]
        if a > b:
            lst[j] = b
            lst[j + 1] = a

print(lst[0])
print(lst[n // 2])
print(lst[n - 1])
print((time.perf_counter() - start) * 1000)
