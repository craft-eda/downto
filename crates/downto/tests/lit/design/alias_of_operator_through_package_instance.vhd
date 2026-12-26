-- An alias of "&" in a generic package denotes "&" in its instance, in a
-- concurrent statement and in the value of a constant (LRM 4.9, 6.6.3, 9.2.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant y : type {{[0-9]+}} = (1, 2)
-- CHECK: s <= (u(0 to 0) & u(1 to 1))
-- FILE: t.vhd
package g is
  generic (type t);
  type arr is array (natural range <>) of t;
  alias cat is "&"[arr, arr return arr];
end package;
package gi is new work.g generic map (t => integer);
entity top is
end entity;
architecture a of top is
  constant y : work.gi.arr := work.gi.cat((0 => 1), (0 => 2));
  signal s, u : work.gi.arr(0 to 1);
begin
  s <= work.gi.cat(u(0 to 0), u(1 to 1));
end architecture;
