-- An attribute of activity of a signal that is the actual of an output by an
-- external name elsewhere reads the activity of the driver behind that port, which
-- has no item. The output beside it has one (WS-2, WS-11, LRM 8.7, 14.7.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.hold(rtl)
-- CHECK: port z : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for z
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: sources of z: process 0; unresolved
-- CHECK-NEXT: sources of x: external in :top:h by :top; unresolved
-- CHECK-NEXT: sources of y: external in :top:h by :top; unresolved
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of q
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: sources of q: process 0; unresolved
-- CHECK-NEXT: sources of r: item 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port z : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:h:x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:h:y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance h in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => z
-- CHECK-NEXT: instance u in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => global 0
-- CHECK-NEXT: port 2 => global 1
-- CHECK-NEXT: sources of z: instance 0 connection 0; unresolved
-- CHECK-NEXT: sources of :top:h:x: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of :top:h:y: instance 1 connection 2; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of q has no item: the design reads the activity of q (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of z has no item: the process does not wait for z (in work.hold(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; q, r : out bit);
end entity;
architecture rtl of leaf is
begin
  q <= i;
  r <= i;
end architecture;
entity hold is
  port (z : out bit);
end entity;
architecture rtl of hold is
  signal x, y : bit;
begin
  process (x'transaction)
  begin
    z <= not z;
  end process;
end architecture;
entity top is
  port (d : in bit; z : out bit);
end entity;
architecture rtl of top is
begin
  h : entity work.hold port map (z);
  u : entity work.leaf port map (d, << signal h.x : bit >>, << signal h.y : bit >>);
end architecture;
