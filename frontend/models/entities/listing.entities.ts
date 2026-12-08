export interface IListingAuthor {
  id: string;
  username: string | null;
  first_name: string | null;
  last_name: string | null;
  avatar_url: string | null;
}

export interface IListing {
  id: string;
  title: string;
  description: string;
  price: number;
  images: string[];
  created_by: IListingAuthor;
  created_at: number;
  updated_at: number;
}
