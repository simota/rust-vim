" rust-vim configuration example
"
" Install:  cp examples/init.vim ~/.config/rust-vim/init.vim
" Try:      rust-vim -u examples/init.vim <file>
"
" Extensions are not configured here; a default build includes them
"   cargo install --path crates/rust-vim --locked
" and they are enabled per launch:
"   syntax  tree-sitter highlighting is automatic for Rust, Python, JavaScript,
"           TypeScript, Go and Markdown files
"   lsp     RUST_VIM_LSP_SERVER=rust-analyzer rust-vim src/main.rs
"           diagnostics are underlined; see the LSP mappings below
"   lua     RUST_VIM_LUA=~/.config/rust-vim/hooks.lua rust-vim <file>

" Buffers and files
set hidden
set autoread
set fileformats=unix,dos
set fileencodings=utf-8,cp932,euc-jp,latin1
set viminfo='1000,<100,s10,h
set history=1000

" Display
set number
set cursorline
set ruler
set laststatus=2
set showtabline=2
set showmode
set report=0

" Indentation
set expandtab
set tabstop=4
set shiftwidth=4
set backspace=indent,eol,start
set nojoinspaces
set nostartofline

" Search
set incsearch
set hlsearch
set ignorecase
set smartcase
set wrapscan

" Command-line completion
set wildmenu
set wildmode=longest:full,full
set wildignore=*.o,*.obj,*.swp,*/.git/*,*/target/*

" Windows
set splitbelow
set splitright

" Key timing
set timeout
set timeoutlen=500
set ttimeout
set ttimeoutlen=10

" Mappings
nnoremap Y y$
nnoremap <C-h> <C-w>h
nnoremap <C-j> <C-w>j
nnoremap <C-k> <C-w>k
nnoremap <C-l> <C-w>l

" Emacs-style keys: readline keys and Alt-Left/Alt-Right word motion in Insert
" mode and on the command line, plus line start/end, paging and word motion in
" Normal mode
set emacskeys
nnoremap <C-a> 0
nnoremap <C-e> $
nnoremap <C-f> <C-d><C-d>
nnoremap <C-b> <C-u><C-u>
nnoremap <C-n> <C-f>
nnoremap <C-p> <C-b>
nnoremap <M-Right> w
nnoremap <M-Left> b

" Everyday Ex commands: clear search highlighting, walk and list buffers
nnoremap <Space>h :nohlsearch<CR>
nnoremap <Space>b :ls<CR>
nnoremap [b :bprevious<CR>
nnoremap ]b :bnext<CR>
nnoremap <Space>d :bdelete<CR>

" LSP commands (with the lsp feature and RUST_VIM_LSP_SERVER set)
nnoremap <Space>gd :lspdefinition<CR>
nnoremap <Space>k :lsphover<CR>
nnoremap <Space>n :lspdiagnext<CR>
nnoremap <Space>p :lspdiagprev<CR>
nnoremap <Space>l :lspdiagnostics<CR>
