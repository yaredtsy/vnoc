class Model:
    """A record a store keeps: it has an id and can say what it holds."""

    def __init__(self, id):
        self.id = id

    def to_dict(self):
        return dict(vars(self))
