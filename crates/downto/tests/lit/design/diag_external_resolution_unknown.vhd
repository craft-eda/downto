-- The resolution of a signal that is not known is one unknown for all external
-- names of it. One of a signal of the unit itself is unknown in its place, as the
-- signal has the reason already (DS-9, DS-12, LRM 6.4.2.3, 8.7).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: how signal q is resolved: error, DT0206 at t.vhd:{{[0-9.]+}}: nowhere is not declared
-- CHECK-NEXT: unknown 1: how the target is resolved: error, DT0206 at t.vhd:{{[0-9.]+}}: nowhere is not declared
-- CHECK-NEXT: unknown 2: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- CHECK: signal q : type 0, resolution unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK: global 0 :top:u:o : type 0, resolution unknown 1 at t.vhd:{{[0-9.]+}}
-- CHECK: process in block 0: process at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 <= force in '0'
-- CHECK-NEXT: global 0 <= release in
-- CHECK-NEXT: global 0 <= '1'
-- CHECK-NEXT: unknown 2 <= '0'
-- CHECK-NEXT: r <= unknown 3
-- CHECK-NEXT: t <= unknown 4
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0206]: nowhere is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nowhere is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name of a signal of the unit whose subtype or resolution is not known (in work.top(rtl))
-- FILE: t.vhd
entity sub is
  port (o : nowhere bit);
end entity;
architecture a of sub is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s, t, r : bit;
  signal q : nowhere bit;
  alias far is << signal .top.u.o : bit >>;
  alias near is << signal .top.q : bit >>;
begin
  u : entity work.sub port map (s);
  process
  begin
    far <= force '0';
    far <= release;
    << signal u.o : bit >> <= '1';
    near <= '0';
    r <= near;
    t <= << signal q : bit >>;
    wait;
  end process;
end architecture;
