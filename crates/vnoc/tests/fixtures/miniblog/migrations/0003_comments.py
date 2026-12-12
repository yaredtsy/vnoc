def upgrade(schema):
    schema["comment"] = ["id", "post_id", "author_id", "message"]


def downgrade(schema):
    del schema["comment"]
