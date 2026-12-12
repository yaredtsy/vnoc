from blog.models.base import Model


class Post(Model):
    def __init__(self, id, author_id, title, body):
        super().__init__(id)
        self.author_id = author_id
        self.title = title
        self.body = body
        self.tags = []

    def excerpt(self, size=40):
        return self.body[:size]
