pub const DATABASE_URL: &str = "postgresql://postgres:2012@localhost:5432/books";
pub const DATABASE_RESET: &str = "drop table books;";
pub const BOOK_CREATE: &str = "
create table if not exists books (
    name varchar(255) primary key not null,
    category varchar(255) not null,
    author varchar(255) not null,
    rating integer not null check(rating >= 0 and rating <= 10),
    finished boolean not null
);";
pub const BOOK_ADD: &str = "
insert into books values ($1, $2, $3, $4, $5);";
pub const BOOK_DELETE: &str = "
delete from books where name = $1;";
pub const BOOK_LIST: &str = "
select * from books
";
pub const BOOK_MUTATE: &str = "
update books
    set name = $1,
        category = $2,
        author = $3,
        rating = $4,
        finished = $5
    where name = $6;
";
