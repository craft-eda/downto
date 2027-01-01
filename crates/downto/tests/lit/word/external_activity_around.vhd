-- A port with an external name as its actual is joined to the object of that name,
-- and by this to the signal around the unit that has the object. An attribute of
-- activity of the port reads that of all three, so the driver of `s` has no item.
-- The signal beside it has one (WS-2, WS-11, LRM 8.7, 14.7.3.1, 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.hold(rtl)
-- CHECK: port p : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (sensitivity) at t.vhd:{{[0-9.]+}}: the process does not wait for n
-- CHECK-NEXT: without item: n
-- CHECK-NEXT: sources of n: process 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port a : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:h:p : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance h in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance u in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => global 0
-- CHECK-NEXT: port 1 => n
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: sources of n: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of s: process 0; unresolved
-- CHECK-NEXT: sources of t: item 0; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0713]: the driver of n has no item: the process does not wait for n (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design reads the activity of s (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; n : out bit);
end entity;
architecture rtl of leaf is
begin
  process (i'transaction)
  begin
    n <= not n;
  end process;
end architecture;
entity hold is
  port (p : in bit; q : out bit);
end entity;
architecture rtl of hold is
  signal x : bit;
begin
  q <= x;
end architecture;
entity top is
  port (a, b : in bit; n : out bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
begin
  s <= a;
  t <= b;
  h : entity work.hold port map (s, open);
  u : entity work.leaf port map (<< signal h.p : bit >>, n);
end architecture;
