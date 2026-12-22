# https://leetcode.com/problems/minimum-deletions-for-at-most-k-distinct-characters/

class Solution:
    def minDeletion(self, s: str, k: int) -> int:
        freq = {}
        res = 0

        for char in s:
            freq[char] = freq.get(char, 0) + 1

        d = len(freq)

        freq = [(v, k) for k, v in freq.items()]
        heapq.heapify(freq)

        while d > k:
            f, char = heapq.heappop(freq)
            res += f
            d -= 1

        return res
