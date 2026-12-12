def save_comment(store, comment):
    store.put("comment", comment)
    return comment


def comments_for(store, post_id):
    return [c for c in store.all("comment") if c.post_id == post_id]
