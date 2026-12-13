# https://leetcode.com/problems/replace-all-digits-with-characters/

class Solution:
    def replaceDigits(self, s: str) -> str:
        res = []

        def shift(char: str, num: int) -> str:
            return chr(ord(char) + num)

        for i in range(len(s)):
            if i % 2 == 0:
                res.append(s[i])
                continue

            res.append(shift(s[i - 1], int(s[i])))

        return "".join(res)
