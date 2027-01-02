# https://leetcode.com/problems/second-largest-digit-in-a-string/

class Solution:
    def secondHighest(self, s: str) -> int:
        a, b = "-1", "-1"

        for char in s:
            if not char.isdigit():
                continue

            if char == a or char == b:
                continue

            if char > a:
                a, b = char, a
            elif char > b:
                b = char

        return int(b) if b != "-1" else -1
