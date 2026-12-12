from blog.models.base import Model


class User(Model):
    def __init__(self, id, name):
        super().__init__(id)
        self.name = name
