-- For a port of mode inout or linkage the types agree in each direction: what
-- the actual part gives is of the type of the port, and what the formal part
-- gives of that of the actual. A conversion to another type in one part alone
-- leaves the other direction without one (LRM 6.5.7.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode inout drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode linkage reads its actual, and the actual part has no conversion (LRM 6.5.7.1)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type integer where type bit is required: port q of mode linkage drives its actual, and the formal part has no conversion (LRM 6.5.7.1)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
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
  signal i, j : integer;
  signal b, c : bit;
begin
  formal_alone : entity work.leaf port map (b2i(q) => i);
  actual_alone : entity work.leaf port map (q => i2b(i));
  formal_of_part : entity work.vec port map (b2i(q(0)) => i, q(1) => b);
  actual_of_part : entity work.vec port map (q(0) => i2b(i), q(1) => b);
  linkage_formal : entity work.link port map (b2i(q) => i);
  linkage_actual : entity work.link port map (q => i2b(i));
  both : entity work.leaf port map (b2i(q) => i2b(i));
  same_type_formal : entity work.leaf port map (inv(q) => b);
  same_type_actual : entity work.leaf port map (q => inv(b));
  both_of_part : entity work.vec port map (b2i(q(0)) => i2b(i), b2i(q(1)) => i2b(j));
end architecture;
