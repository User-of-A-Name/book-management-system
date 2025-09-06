<center>

# A CLI book-tracking application written in rust
</center>

## CLI Docs:
#### Usage: book.exe \<COMMAND\>
#### 
#### Commands:
####     add
####     delete
####     mutate
####     list
####     find
####     clear
####     help
#### 
#### Options:
####     -h, --help
#### 
#### 
#### Usage: book.exe add [OPTIONS] --category \<CATEGORY\> --author \<AUTHOR\> --rating \<RATING\> #### \<NAME\>
#### 
#### Arguments:
####     \<NAME\>
#### 
#### Options:
####     -c, --category \<CATEGORY\>
####     -a, --author \<AUTHOR\>
####     -r, --rating \<RATING\>
####     -f, --finished
####     -h, --help
#### 
#### 
#### Usage: book.exe delete \<NAME\>
#### 
#### Arguments:
####     \<NAME\>
#### 
#### Options:
####     -h, --help
#### 
#### 
#### Usage: book.exe mutate [OPTIONS] --name \<NAME\> --category \<CATEGORY\> --author \<AUTHOR\> #### --rating \<RATING\> \<MUTATE_BOOK_NAME\>
#### 
#### Arguments:
####     \<MUTATE_BOOK_NAME\>
#### 
#### Options:
####     -n, --name \<NAME\>
####     -c, --category \<CATEGORY\>
####     -a, --author \<AUTHOR\>
####     -r, --rating \<RATING\>
####     -f, --finished
####     -h, --help
#### 
#### 
#### Usage: book.exe list [OPTIONS]
#### 
#### Options:
####     -v, --verbose
####     -l, --limit \<LIMIT\>
####     -h, --help
#### 
#### 
#### Usage: book.exe clear
#### 
#### Options:
####     -h, --help