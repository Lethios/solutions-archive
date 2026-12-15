# https://leetcode.com/problems/find-all-groups-of-farmland/

from collections import deque


class Solution:
    def findFarmland(self, land: list[list[int]]) -> list[list[int]]:
        m, n = len(land), len(land[0])
        seen = set()

        res = []

        for i in range(m):
            for j in range(n):
                if land[i][j] == 1 and (i, j) not in seen:
                    tl = (i, j)
                    br = (i, j)

                    queue = deque([tl])
                    seen.add(tl)

                    dirs = [(1, 0), (0, 1), (-1, 0), (0, -1)]

                    while queue:
                        x, y = queue.popleft()

                        br = (max(br[0], x), max(br[1], y))

                        for dx, dy in dirs:
                            nx, ny = x + dx, y + dy

                            if 0 <= nx < m and 0 <= ny < n:
                                if land[nx][ny] == 1 and (nx, ny) not in seen:
                                    queue.append((nx, ny))
                                    seen.add((nx, ny))

                    res.append([*tl, *br])

        return res
