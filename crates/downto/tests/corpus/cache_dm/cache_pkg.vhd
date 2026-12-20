library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package cache_pkg is
  type geometry_t is record
    addr_bits   : positive;
    word_bytes  : positive;
    line_words  : positive;
    lines       : positive;
  end record;

  function log2(n : positive) return natural;
  function offset_bits(g : geometry_t) return natural;
  function index_bits(g : geometry_t) return natural;
  function tag_bits(g : geometry_t) return natural;
  function capacity(g : geometry_t) return positive;
  function lines_for(capacity_bytes, line_words, word_bytes : positive) return positive;
end package cache_pkg;

package body cache_pkg is
  function log2(n : positive) return natural is
    variable remaining : positive := n;
    variable result    : natural := 0;
  begin
    while remaining > 1 loop
      assert remaining mod 2 = 0
        report integer'image(n) & " is not a power of two" severity failure;
      remaining := remaining / 2;
      result := result + 1;
    end loop;
    return result;
  end function;

  function offset_bits(g : geometry_t) return natural is
  begin
    return log2(g.word_bytes) + log2(g.line_words);
  end function;

  function index_bits(g : geometry_t) return natural is
  begin
    return log2(g.lines);
  end function;

  function tag_bits(g : geometry_t) return natural is
  begin
    return g.addr_bits - index_bits(g) - offset_bits(g);
  end function;

  function capacity(g : geometry_t) return positive is
  begin
    return g.lines * g.line_words * g.word_bytes;
  end function;

  function lines_for(capacity_bytes, line_words, word_bytes : positive) return positive is
  begin
    return capacity_bytes / (line_words * word_bytes);
  end function;
end package body cache_pkg;
