-- An association with an error in its types connects nothing. Its error is the
-- reason, and the other parts of the port that it leaves whole stay known
-- (LRM 6.5.7.1).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the actual of port q of instance formal_alone: error, DT0302 at t.vhd:{{[0-9.]+}}: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: unknown 1: the actual of port q of instance actual_alone: error, DT0302 at t.vhd:{{[0-9.]+}}: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK: unknown 2: the actual of port q of instance formal_of_part: error, DT0302 at t.vhd:{{[0-9.]+}}: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: unknown 3: the actual of port q of instance actual_of_part: error, DT0302 at t.vhd:{{[0-9.]+}}: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK: instance formal_alone in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => unknown 0
-- CHECK: instance actual_alone in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => unknown 1
-- CHECK: instance formal_of_part in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0 => unknown 2
-- CHECK: instance actual_of_part in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK: port 0(0) => unknown 3
-- CHECK: port 0(1) => c
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- FILE: t.vhd
package p is
  function b2i (b : bit) return integer;
  function i2b (i : integer) return bit;
  function inv (b : bit) return bit;
end package;
entity leaf is
  port (q : inout bit);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity vec is
  port (q : inout bit_vector(0 to 1));
end entity;
architecture rtl of vec is
begin
end architecture;
entity link is
  port (q : linkage bit);
end entity;
architecture rtl of link is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal i, j, k, l : integer;
  signal b, c : bit;
begin
  formal_alone : entity work.leaf port map (b2i(q) => i);
  actual_alone : entity work.leaf port map (q => i2b(l));
  formal_of_part : entity work.vec port map (b2i(q(0)) => j, q(1) => b);
  actual_of_part : entity work.vec port map (q(0) => i2b(k), q(1) => c);
end architecture;
