class Block:
    def __init__(self, number, length):
        self.number = number
        self.length = length
        self.neighbours = []

    def join(self, other):
        self.neighbours.append(other)


blocks = [Block(n, 1000 + n % 7 * 50) for n in range(2_000)]
for first, second in zip(blocks, blocks[1:]):
    first.join(second)
longest = sorted(blocks, key=lambda block: (-block.length, block.number))[:10]
names = {f"block {block.number}": block.length for block in blocks}
text = ", ".join(sorted(names))
total = sum(names.values())
