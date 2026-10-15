import time
import math
start = time.perf_counter()
n = 1_000_000
prime = [True] * (n + 1)
prime[0] = False
prime[1] = False

for p in range(2, int(math.sqrt(n)) + 1):
    if prime[p]:
        for i in range(p*p, n + 1, p):
          prime[i] = False
            # prime[p*p::p] = [False] * len(prime[p*p::p])


# print("\n".join(str(p) for p in range(2, n+1) if prime[p]))

# import sys
for i in range(2, n+1):
    if prime[i]:
        print(i)
        # sys.stdout.write(str(i) + '\n')
print((time.perf_counter() - start) * 1000)
