import type { Comment, Post } from "./types";

export const routes = {
  "/posts": () => "/posts",
  "/comments": () => "/comments",
};

export function fetchPosts(): Promise<Post[]>;
export function fetchPosts(word: string): Promise<Post[]>;
export async function fetchPosts(word?: string): Promise<Post[]> {
  const path = word === undefined ? routes["/posts"]() : `${routes["/posts"]()}/find?word=${word}`;
  const response = await fetch(path);
  return response.json();
}

export async function fetchComments(postId: number): Promise<Comment[]> {
  const response = await fetch(`${routes["/comments"]()}?post_id=${postId}`);
  return response.json();
}
