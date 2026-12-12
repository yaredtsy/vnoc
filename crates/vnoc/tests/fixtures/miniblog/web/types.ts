export interface Post {
  id: number;
  authorId: number;
  title: string;
  body: string;
  tags: string[];
}

export interface Comment {
  id: number;
  postId: number;
  message: string;
}
