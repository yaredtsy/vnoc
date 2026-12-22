def initials(full_name):
    """The first letter of each word, in capitals: "ada lovelace" gives "AL"."""
    return "".join(word[0] for word in full_name.split(" ")).upper()
