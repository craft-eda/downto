-- An external name whose subtype indication has an error can be of another type
-- than the object at its path. It is unknown, as an alias of it is because of
-- the error (DS-12, LRM 6.3, 8.7).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: a name of the sensitivity list: error, DT0309 at t.vhd:{{[0-9.]+}}: an index constraint needs an array type, and bit is an enumeration type
-- CHECK-NEXT: unknown 1: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the target: error, DT0309 at t.vhd:{{[0-9.]+}}: an index constraint needs an array type, and bit is an enumeration type
-- CHECK: process p in block 0: process on list unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: o <= unknown 1
-- CHECK-NEXT: o <= unknown 2
-- CHECK-NEXT: o <= unknown 3
-- CHECK-NEXT: unknown 4 <= '1'
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0309]: an index constraint needs an array type, and bit is an enumeration type
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- FILE: t.vhd
package p is
  signal sh : bit_vector(1 downto 0);
  constant lib : bit_vector(1 downto 0) := "01";
end package;
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : bit_vector(3 downto 0);
  constant k : bit_vector(3 downto 0) := "0110";
begin
end architecture;
entity top is
  port (o : out bit);
end entity;
architecture rtl of top is
  alias lo is << signal .top.u.s : bit(3 downto 0) >>;
begin
  u : entity work.leaf;
  p : process (lo) is
  begin
    o <= << constant .top.u.k : bit(3 downto 0) >>;
    o <= << signal @work.p.sh : bit(1 downto 0) >>;
    o <= << constant @work.p.lib : bit(1 downto 0) >>;
    lo <= '1';
  end process;
end architecture;
