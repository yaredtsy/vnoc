from blog.models.base import Model
from blog.models.post import Post


class Tag(Model):
    def __init__(self, id, name):
        super().__init__(id)
        self.name = name


def tag_post(post: Post, name):
    """Add a tag's name to a post, once."""
    if name not in post.tags:
        post.tags.append(name)
    return post
