# https://leetcode.com/problems/toggle-light-bulbs/

class Solution:
    def toggleLightBulbs(self, bulbs: list[int]) -> list[int]:
        arr = [False] * 101

        for bulb in bulbs:
            arr[bulb] = not arr[bulb]

        res = []

        for i in range(1, 101):
            if arr[i]:
                res.append(i)

        return res
