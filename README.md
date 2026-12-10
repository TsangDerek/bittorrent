### Rust Bittorrent

hello. i am learning rust in my systems programming class which i have found very interesting.
we are working on writing a memory allocator from scratch (which I should be working on rn) 
but I wanted to learn more about rust. hence I am going to try the write a torrenting client in rust
I think it should be pretty barebones with hopefully a cli interface? not sure how well that will pan out
but. I am sure i will learn a lot along the way. will be following this documentation https://www.bittorrent.org/beps/bep_0003.html 

also i will only be using nvim throughout this journey. 
though i am not based enough to be a vim or emacs user. smh
### Progress
The first part of writing a bittorrent client is to write a bencoder:

- Strings are length-prefixed base ten followed by a colon and the string.
  For example 4:spam corresponds to 'spam'.
- Integers are represented by an 'i' followed by the number in base 10 followed by an 'e'.
  For example i3e corresponds to 3 and i-3e corresponds to -3. Integers have no size limitation.
  i-0e is invalid. All encodings with a leading zero, such as i03e, are invalid, other than i0e, which of course corresponds to 0.
- Lists are encoded as an 'l' followed by their elements (also bencoded) followed by an 'e'.
  For example l4:spam4:eggse corresponds to ['spam', 'eggs'].
- Dictionaries are encoded as a 'd' followed by a list of alternating keys and their corresponding values followed by an 'e'.
  For example, d3:cow3:moo4:spam4:eggse corresponds to {'cow': 'moo', 'spam': 'eggs'} and d4:spaml1:a1:bee corresponds to {'spam': ['a', 'b']}.
  Keys must be strings and appear in sorted order (sorted as raw strings, not alphanumerics).

12/07/2026 finished writing the Int parser, Byte String parser, and list parser
12/09/2026 finished writing decoder
