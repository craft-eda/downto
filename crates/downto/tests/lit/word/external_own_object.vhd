-- An external name of a signal of the unit itself is the signal, also where its
-- block stands after the name or its path leaves the unit first. The unit has
-- no global for it, and the process is its source as any other (WS-10, WS-11,
-- LRM 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 b in 0: block at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal deep : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign deep : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: deep
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: s
-- CHECK-NEXT: process in block 1 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: deep
-- CHECK-NEXT: sources of q: item 1; unresolved
-- CHECK-NEXT: sources of r: item 2; unresolved
-- CHECK-NEXT: sources of s: item 3; unresolved
-- CHECK-NEXT: sources of deep: item 0; unresolved
-- FILE: t.vhd
entity top is
  port (d : in bit; q, r : out bit);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  << signal .top.b.deep : bit >> <= d;
  q <= << signal b.deep : bit >>;
  b : block
    signal deep : bit;
  begin
    << signal ^.s : bit >> <= deep;
  end block;
  r <= s;
end architecture;
