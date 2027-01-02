-- A subprogram that a generic denotes can name signals of a design entity around
-- the unit, so where such a unit has something the design does not know, as the
-- call of that subprogram here, every driver is refused (WS-2, LRM 6.5.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.mid(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know subprogram active
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of p: unknown; unresolved
-- CHECK-NEXT: sources of o: process 0, unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: sources of z: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of s: process 0; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram active is declared around an instance of the design entity, which is not followed (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of o has no item: the design does not know subprogram active (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: subprogram active is declared around an instance of the design entity, which is not followed (in work.mid(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.top(rtl))
-- FILE: t.vhd
entity mid is
  generic (impure function f return boolean);
  port (p : in bit; o : out bit);
end entity;
architecture rtl of mid is
begin
  process (p) begin
    if f then o <= '1'; end if;
  end process;
end architecture;
entity top is
  generic (n : integer := 2);
  port (a, b : in bit; z : out bit);
end entity;
architecture rtl of top is
  signal s : bit;
  impure function active return boolean is
  begin
    return s'active;
  end function;
begin
  s <= a when n = 2 else b;
  m : entity work.mid generic map (active) port map (b, z);
end architecture;
