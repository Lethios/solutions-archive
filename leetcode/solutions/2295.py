# https://leetcode.com/problems/replace-elements-in-an-array/

class Solution:
    def arrayChange(self, nums: list[int], operations: list[list[int]]) -> list[int]:
        nums = {v: i for i, v in enumerate(nums)}

        for op in operations:
            idx = nums.pop(op[0])
            nums[op[1]] = idx

        return [num for (_, num) in sorted((v, k) for k, v in nums.items())]
