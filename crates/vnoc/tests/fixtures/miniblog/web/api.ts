import type { Comment, Post } from "./types";

export const routes = {
  "/posts": () => "/posts",
  "/comments": () => "/comments",
};

export class PostQuery {
  private text = "";

  get word(): string {
    return this.text;
  }

  set word(value: string) {
    this.text = value.trim();
  }
}

const query = new PostQuery();

export function fetchPosts(): Promise<Post[]>;
export function fetchPosts(word: string): Promise<Post[]>;
export async function fetchPosts(word?: string): Promise<Post[]> {
  query.word = word ?? "";
  const path = query.word === "" ? routes["/posts"]() : `${routes["/posts"]()}/find?word=${query.word}`;
  const response = await fetch(path);
  return response.json();
}

export async function fetchComments(postId: number): Promise<Comment[]> {
  const response = await fetch(`${routes["/comments"]()}?post_id=${postId}`);
  return response.json();
}
