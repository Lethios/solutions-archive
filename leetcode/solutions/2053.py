# https://leetcode.com/problems/kth-distinct-string-in-an-array/

class Solution:
    def kthDistinct(self, arr: list[str], k: int) -> str:
        freq = {}

        for x in arr:
            freq[x] = freq.get(x, 0) + 1

        i = 0
        for key, val in freq.items():
            if val > 1:
                continue

            i += 1

            if i == k:
                return key

        return ""
