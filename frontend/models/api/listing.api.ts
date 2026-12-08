import type { IListing } from "../entities/listing.entities";
import type { IMetaPagination } from "./meta.api";
import type { TStatus } from "./status.api";

export interface IListingsResponse {
  data: IListing[];
  status: TStatus;
  meta: IMetaPagination;
}
