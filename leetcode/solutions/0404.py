# https://leetcode.com/problems/sum-of-left-leaves/

# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def sumOfLeftLeaves(self, root: TreeNode | None) -> int:
        res = 0

        def traverse(node, is_left):
            nonlocal res

            if node.left or node.right:
                if node.left:
                    traverse(node.left, True)

                if node.right:
                    traverse(node.right, False)
            else:
                if is_left:
                    res += node.val

        traverse(root, False)

        return res
