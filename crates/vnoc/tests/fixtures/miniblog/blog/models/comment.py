from blog.models.base import Model


class Comment(Model):
    def __init__(self, id, post_id, author_id, message):
        super().__init__(id)
        self.post_id = post_id
        self.author_id = author_id
        self.message = message
