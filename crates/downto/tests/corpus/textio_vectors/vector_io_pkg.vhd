-- Reading and writing test vector files with std.textio.
--
-- A vector file holds comment lines starting with '#' and vector lines of
-- the form `INDEX HEXWORD ONES PARITY LZC TZC TAG`, where TAG is a short
-- word without spaces.
library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

package vector_io_pkg is
  constant MAX_WIDTH : positive := 32;

  type vector_t is record
    index  : natural;
    word   : std_ulogic_vector(MAX_WIDTH - 1 downto 0);
    ones   : natural;
    parity : bit;
    lzc    : natural;
    tzc    : natural;
    tag    : string(1 to 4);
  end record vector_t;

  procedure write_comment (file f : text; text_of : in string);
  procedure write_vector (file f : text; v : in vector_t; width : in positive);
  -- Reads the next vector line, skipping comments and blank lines. `found`
  -- is false at end of file.
  procedure read_vector (
    file f      : text;
    variable v  : out vector_t;
    width       : in positive;
    found       : out boolean;
    line_number : inout natural);

  function status_image (s : file_open_status) return string;
end package vector_io_pkg;

package body vector_io_pkg is
  procedure write_comment (file f : text; text_of : in string) is
    variable l : line;
  begin
    write(l, string'("# "));
    write(l, text_of);
    writeline(f, l);
  end procedure write_comment;

  procedure write_vector (file f : text; v : in vector_t; width : in positive) is
    variable l : line;
  begin
    write(l, v.index, right, 5);
    write(l, ' ');
    hwrite(l, v.word(width - 1 downto 0));
    write(l, ' ');
    write(l, v.ones);
    write(l, ' ');
    write(l, v.parity);
    write(l, ' ');
    write(l, v.lzc, left, 3);
    write(l, v.tzc);
    write(l, ' ');
    write(l, v.tag);
    writeline(f, l);
  end procedure write_vector;

  procedure read_vector (
    file f      : text;
    variable v  : out vector_t;
    width       : in positive;
    found       : out boolean;
    line_number : inout natural) is
    variable l    : line;
    variable ok   : boolean;
    variable word : std_ulogic_vector(width - 1 downto 0);
    variable ch   : character;
  begin
    found := false;
    while not endfile(f) loop
      readline(f, l);
      line_number := line_number + 1;
      next when l'length = 0;
      next when l(l'low) = '#';
      read(l, v.index, ok);
      assert ok report "line " & integer'image(line_number) & ": bad index" severity failure;
      hread(l, word, ok);
      assert ok report "line " & integer'image(line_number) & ": bad word" severity failure;
      v.word := (others => '0');
      v.word(width - 1 downto 0) := word;
      read(l, v.ones);
      read(l, v.parity);
      read(l, v.lzc);
      read(l, v.tzc);
      -- Skip the separator before the tag.
      read(l, ch);
      read(l, v.tag);
      deallocate(l);
      found := true;
      return;
    end loop;
  end procedure read_vector;

  function status_image (s : file_open_status) return string is
  begin
    return file_open_status'image(s);
  end function status_image;
end package body vector_io_pkg;
