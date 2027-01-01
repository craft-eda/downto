-- An external name as the actual of a port. A port of mode out is a source of
-- the object in the unit of the object, one of mode in is none. A call of a
-- conversion function is of the object, and an expression with an external name
-- of a signal is not static, so it makes an anonymous signal (WS-10, WS-11, LRM
-- 6.5.6.3, 6.5.7.1, 8.7, 9.4.3, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.store(rtl)
-- CHECK: signal x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal z : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of y: external in :top:m by :top; unresolved
-- CHECK-NEXT: sources of z: external in :top:m by :top; unresolved
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not i)
-- CHECK-NEXT: sources of o: item 0; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 b in 0: block at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => global 2
-- CHECK-NEXT: port 1 => (not global 1) : type 3
-- CHECK-NEXT: global 0 :top:m:x : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:m:y : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:m:z : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance m in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u0 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => global 0
-- CHECK-NEXT: port 1 => global 1
-- CHECK-NEXT: instance u1 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => subprogram 0(global 0) : type 0
-- CHECK-NEXT: port 1 => q(0)
-- CHECK-NEXT: instance u2 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => (global 0 and d) : type 3
-- CHECK-NEXT: port 1 => q(1)
-- CHECK-NEXT: instance u3 in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => global 0
-- CHECK-NEXT: port 1 => q(2)
-- CHECK-NEXT: instance u4 in block 1: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => (not global 0) : type 3
-- CHECK-NEXT: port 1 => q(3)
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign p : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: signal <b.i> in block 0 for block 1 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <b.i> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not global 1)
-- CHECK-NEXT: signal <u2.i> in block 0 for instance 3 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u2.i> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (global 0 and d)
-- CHECK-NEXT: signal <u3.i> in block 0 for instance 4 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u3.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0
-- CHECK-NEXT: signal <u4.i> in block 1 for instance 5 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u4.i> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not global 0)
-- CHECK-NEXT: sources of q: instance 2 connection 1, instance 3 connection 1, instance 4 connection 1, instance 5 connection 1; unresolved
-- CHECK-NEXT: sources of p: item 0; unresolved
-- CHECK-NEXT: sources of :top:m:y: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of :top:m:z: block 1 connection 0; unresolved
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
begin
  o <= not i;
end architecture;
entity store is
end entity;
architecture rtl of store is
  signal x, y, z : bit;
begin
end architecture;
entity top is
  port (d : in bit; q : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
  function inverse (x : bit) return bit is
  begin
    return not x;
  end function;
begin
  m : entity work.store;
  u0 : entity work.leaf
    port map (i => << signal .top.m.x : bit >>, o => << signal .top.m.y : bit >>);
  u1 : entity work.leaf
    port map (i => inverse(<< signal .top.m.x : bit >>), o => q(0));
  u2 : entity work.leaf
    port map (i => << signal .top.m.x : bit >> and d, o => q(1));
  u3 : entity work.leaf
    port map (i => inertial << signal .top.m.x : bit >>, o => q(2));
  b : block
    port (p : out bit; i : in bit);
    port map (p => << signal .top.m.z : bit >>, i => not << signal .top.m.y : bit >>);
    alias seen is << signal .top.m.x : bit >>;
  begin
    p <= i;
    u4 : entity work.leaf port map (i => not seen, o => q(3));
  end block;
end architecture;
