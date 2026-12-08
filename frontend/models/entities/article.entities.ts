import type { IUser } from "./user.entities";

export interface IArticleType {
  id: number;
  title: string;
  created_at: number;
  updated_at: number;
}

export interface IArticle {
  title: string;
  content: string;
  created_at: number;
  created_by: IUser;
  id: string;
  is_confirmed: boolean;
  last_edited_by: IUser;
  updated_at: number;
  article_type: IArticleType;
  stars_count: number;
  comment_count: number;
  is_starred: boolean;
}

export type IArticleSimple = Omit<IArticle, "content">;
