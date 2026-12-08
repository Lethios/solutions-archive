# https://leetcode.com/problems/minimum-average-difference/

class Solution:
    def minimumAverageDifference(self, nums: list[int]) -> int:
        n = len(nums)
        prefix = [0] * n
        suffix = [0] * n

        for i in range(n):
            if i == 0:
                prefix[0] = nums[i]
                suffix[n - 1] = 0
                continue

            prefix[i] = prefix[i - 1] + nums[i]
            suffix[n - i - 1] = suffix[n - i] + nums[n - i]

        res = [float("inf"), -1]

        for i, (a, b) in enumerate(zip(prefix, suffix)):
            l, r = a // (i + 1), b // (n - i - 1) if i != n - 1 else 0

            diff = abs(l - r)
            
            if res[0] > diff:
                res = [diff, i]

        return res[1]
