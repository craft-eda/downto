-- An attribute of activity of an external name reads the activity of the object
-- where that is, so its drivers there have no items, nor has one of a signal
-- joined to it by a port. Instances that share a unit share that too, so
-- `other` counts as read. The other signals have their items, also one that
-- only an external name drives (WS-2, WS-11, DS-2, LRM 8.7, 14.7.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal far : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal free : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign free : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: free
-- CHECK-NEXT: sources of o: item 1; unresolved
-- CHECK-NEXT: sources of s: process 0; unresolved
-- CHECK-NEXT: sources of far: external in :top:a by :top; unresolved
-- CHECK-NEXT: sources of free: item 0; unresolved
-- CHECK: unit 1: work.watch(rtl)
-- CHECK: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:a:s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:a:i : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute active reads the time, the activity or a driver
-- CHECK-NEXT: without item: o(0), o(1)
-- CHECK-NEXT: sources of o: process 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal into : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal other : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:a:far : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance a in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => into
-- CHECK-NEXT: port 1 => q(0)
-- CHECK-NEXT: instance b in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => other
-- CHECK-NEXT: port 1 => q(1)
-- CHECK-NEXT: instance w in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => o
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of into
-- CHECK-NEXT: without item: into
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of other
-- CHECK-NEXT: without item: other
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:a:far : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of q: instance 0 connection 1, instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of o: instance 2 connection 0; unresolved
-- CHECK-NEXT: sources of into: process 0; unresolved
-- CHECK-NEXT: sources of other: process 1; unresolved
-- CHECK-NEXT: sources of :top:a:far: item 0; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design reads the activity of s (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the drivers of o(0) and other signals have no items: the attribute active reads the time, the activity or a driver (in work.watch(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of into has no item: the design reads the activity of into (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of other has no item: the design reads the activity of other (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
  signal s, far, free : bit;
begin
  s <= i;
  free <= i;
  o <= free;
end architecture;
entity watch is
  port (o : out bit_vector(0 to 1));
end entity;
architecture rtl of watch is
begin
  process (<< signal ^.a.s : bit >>, << signal ^.a.i : bit >>) begin
    if << signal ^.a.s : bit >>'active then o(0) <= '1'; end if;
    if << signal ^.a.i : bit >>'active then o(1) <= '1'; end if;
  end process;
end architecture;
entity top is
  port (d : in bit; q : out bit_vector(0 to 1); o : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
  signal into, other : bit;
begin
  into <= d;
  other <= d;
  a : entity work.leaf port map (into, q(0));
  b : entity work.leaf port map (other, q(1));
  w : entity work.watch port map (o);
  << signal a.far : bit >> <= d;
end architecture;
