export interface SoftwareAuthor {
  id: string;
  name: string;
  avatar_url: string;
}

export interface PlatformFile {
  platform: string; // "windows" | "macos" | "linux" | "universal"
  download_url: string;
  file_size: number;
  sha256: string;
}

export interface PackageVersion {
  id: string;
  package_id: string;
  version: string;
  changelog: string;
  platforms: PlatformFile[];
  created_at: string;
}

export interface PackageSummary {
  id: string;
  name: string;
  slug: string;
  description: string;
  category: string;
  tags: string[];
  icon: string;
  repository_url: string | null;
  author: SoftwareAuthor;
  is_featured: boolean;
  download_count: number;
  avg_rating: number;
  review_count: number;
  latest_version: string | null;
  created_at: string;
  updated_at: string;
}

export interface PackageDetail extends PackageSummary {
  long_description: string;
  versions: PackageVersion[];
}

export interface Review {
  id: string;
  package_id: string;
  author: SoftwareAuthor;
  rating: number;
  title: string;
  body: string;
  created_at: string;
  updated_at: string;
}

export interface DownloadInfo {
  download_url: string;
  file_size: number;
  sha256: string;
  platform: string;
  version: string;
}

export interface SoftwarePaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

export interface PackageListQuery {
  search?: string;
  category?: string;
  featured?: boolean;
  sort?: 'downloads' | 'rating' | 'latest' | 'name';
  page?: number;
  per_page?: number;
}
