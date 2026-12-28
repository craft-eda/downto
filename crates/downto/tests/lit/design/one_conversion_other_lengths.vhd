-- A port of mode inout with a conversion in one direction alone, and an object
-- with another number of elements. The text does not say what the other
-- direction gives, so the actual is not known (LRM 6.5.7.1, 14.3.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the actual of port q of instance actual: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port q of instance actual is not lowered where a conversion of one direction alone is between objects of other lengths (in work.top(rtl))
-- CHECK: unknown 1: the actual of port q of instance formal: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port q of instance formal is not lowered where a conversion of one direction alone is between objects of other lengths (in work.top(rtl))
-- CHECK: instance same in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => subprogram 0(t) : type 4
-- CHECK: instance actual in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => unknown 0
-- CHECK: instance formal in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => unknown 1
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port q of instance actual is not lowered where a conversion of one direction alone is between objects of other lengths (in work.top(rtl))
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port q of instance formal is not lowered where a conversion of one direction alone is between objects of other lengths (in work.top(rtl))
-- FILE: t.vhd
package p is
  subtype nibble is bit_vector(3 downto 0);
  function low (v : bit_vector) return nibble;
end package;
package body p is
  function low (v : bit_vector) return nibble is
  begin
    return v(3 downto 0);
  end function;
end package body;
entity leaf is
  port (q : inout bit_vector(3 downto 0));
end entity;
architecture rtl of leaf is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal s, r : bit_vector(7 downto 0);
  signal t : bit_vector(0 to 3);
begin
  same : entity work.leaf port map (q => low(t));
  actual : entity work.leaf port map (q => low(s));
  formal : entity work.leaf port map (low(q) => r);
end architecture;
