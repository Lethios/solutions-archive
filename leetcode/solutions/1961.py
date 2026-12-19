# https://leetcode.com/problems/check-if-string-is-a-prefix-of-array/

class Solution:
    def isPrefixString(self, s: str, words: list[str]) -> bool:
        n = len(s)
        m = count = 0

        for w in words:
            m += len(w)
            count += 1

            if m >= n:
                break

        return "".join(words[0:count]) == s
