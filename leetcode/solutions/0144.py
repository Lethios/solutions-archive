# https://leetcode.com/problems/binary-tree-preorder-traversal/

# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right
class Solution:
    def preorderTraversal(self, root: TreeNode | None) -> list[int]:
        res = []

        def traverse(node: TreeNode):
            res.append(node.val)

            if node.left:
                traverse(node.left)

            if node.right:
                traverse(node.right)

        if root:
            traverse(root)

        return res
