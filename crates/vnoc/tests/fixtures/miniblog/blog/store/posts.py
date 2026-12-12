def save_post(store, post):
    store.put("post", post)
    return post


def get_post(store, id):
    return store.get("post", id)


def all_posts(store):
    return store.all("post")


def search_posts(store, word):
    return [post for post in all_posts(store) if word in post.body]
