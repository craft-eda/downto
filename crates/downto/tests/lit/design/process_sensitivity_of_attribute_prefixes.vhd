-- The prefix of an attribute that is no signal adds what it names itself (LRM
-- 10.2), also where that is a whole signal and the attribute has an attribute
-- as its prefix: in the set of `all`, of a concurrent assertion and of a
-- concurrent assignment (DS-9, LRM 11.3, 11.5, 11.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unknown
-- CHECK: process p0 in block 0: process on w at
-- CHECK: process p1 in block 0: assertion on m at
-- CHECK: process p2 in block 0: assignment on m at
-- CHECK: process p3 in block 0: assignment on m(1) at
-- CHECK: process p4 in block 0: process on v at
-- CHECK-NOT: unknown
-- FILE: t.vhd
package types is
  type matrix is array (natural range <>) of bit_vector(0 to 3);
end package;
entity top is
  port (m : in work.types.matrix(0 to 1); v, w : in bit_vector(0 to 3); x, y, z, u : out integer);
end entity;
architecture rtl of top is
begin
  p0 : process (all) begin x <= w'length; end process;
  p1 : assert m'element'length = 4;
  p2 : y <= m'element'length;
  p3 : z <= m(1)'length;
  p4 : process (all) begin u <= v'subtype'length; end process;
end architecture;
