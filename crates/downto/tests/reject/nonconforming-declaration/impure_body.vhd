package seq_pkg is
  function next_id return natural;
  function width_of(n : positive) return natural;
end package seq_pkg;

package body seq_pkg is
  impure function next_id return natural is
  begin
    return 1;
  end function;

  function width_of(n : positive) return natural is
    variable w : natural := 0;
  begin
    while 2 ** w <= n loop
      w := w + 1;
    end loop;
    return w;
  end function;
end package body seq_pkg;

use work.seq_pkg.all;

entity tag_source is
  generic (TAGS : positive := 16);
  port (tag_bits : out natural);
end entity tag_source;

architecture rtl of tag_source is
  constant FIRST : natural := next_id;
begin
  tag_bits <= width_of(TAGS) + FIRST - 1;
end architecture rtl;
