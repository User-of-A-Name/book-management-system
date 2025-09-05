pub const DATABASE_URL: &str = "postgresql://postgres:2012@localhost:5432/postgres";
pub const DATABASE_RESET: &str = "drop table books";
pub const BOOK_CREATE: &str = "
create table if not exists books (
    name varchar(255) primary key not null,
    category varchar(255) not null,
    author varchar(255) not null,
    rating integer not null check(rating >= 0 and rating <= 10),
    finished boolean not null
);";
