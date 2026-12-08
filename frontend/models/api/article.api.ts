import type {
  IArticle,
  IArticleSimple,
  IArticleType,
} from "../entities/article.entities";
import type { IMetaPagination } from "./meta.api";
import type { TStatus } from "./status.api";

export interface IArticleTypesResponse {
  data: IArticleType[];
  status: TStatus;
}

export interface IArticleResponse {
  data: IArticle;
  status: TStatus;
}

export interface IArticlesResponse {
  data: IArticleSimple[];
  status: TStatus;
  meta: IMetaPagination;
}
