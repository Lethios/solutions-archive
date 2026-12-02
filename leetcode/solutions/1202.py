# https://leetcode.com/problems/smallest-string-with-swaps/

class Solution:
    def smallestStringWithSwaps(self, s: str, pairs: list[list[int]]) -> str:
        res = list(s)
        graph = defaultdict(set)

        for p1, p2 in pairs:
            graph[p1].add(p2)
            graph[p2].add(p1)

        seen = set()

        for key in graph.keys():
            if key in seen:
                continue

            queue = deque([key])
            seen.add(key)

            indices, chars = [], []
            indices.append(key)
            chars.append(s[key])

            while queue:
                node = queue.popleft()

                for neigh in graph[node]:
                    if neigh in seen:
                        continue

                    queue.append(neigh)
                    seen.add(neigh)

                    indices.append(neigh)
                    chars.append(s[neigh])

            for i, c in zip(sorted(indices), sorted(chars)):
                res[i] = c

        return "".join(res)
