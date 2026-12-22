# https://leetcode.com/problems/smallest-palindromic-rearrangement-i/

class Solution:
    def smallestPalindrome(self, s: str) -> str:
        n = len(s)

        if n == 1 or n == 2:
            return s

        left = "".join(sorted(s[: n // 2]))

        if n % 2 == 1:
            return left + s[n // 2] + left[::-1]

        return left + left[::-1]
