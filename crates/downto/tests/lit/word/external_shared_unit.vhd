-- Two instances of an entity are one unit where what they name is the same
-- object. A relative path leads to another object from each, which keeps them
-- apart; an absolute path does not (DS-2, WS-10, WS-11, LRM 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.peer(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:g(0):t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:g(0):t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of :top:g(0):t: item 0; unresolved
-- CHECK: unit 1: work.peer(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:g(1):t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:g(1):t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of :top:g(1):t: item 0; unresolved
-- CHECK: unit 2: work.same(rtl)
-- CHECK: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:g(1):t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: global 0
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK: unit 3: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 3 = 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 3 = 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal t : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance p in block 1: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: instance p in block 2: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: instance a in block 0: unit 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => q(0)
-- CHECK-NEXT: instance b in block 0: unit 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => q(1)
-- CHECK-NEXT: sources of q: instance 2 connection 0, instance 3 connection 0; unresolved
-- CHECK-NEXT: sources of t: external in :top by :top:g(0):p; unresolved
-- CHECK-NEXT: sources of t: external in :top by :top:g(1):p; unresolved
-- FILE: t.vhd
entity peer is
  port (d : in bit);
end entity;
architecture rtl of peer is
begin
  process begin
    << signal ^.t : bit >> <= d;
    wait on d;
  end process;
end architecture;
entity same is
  port (q : out bit);
end entity;
architecture rtl of same is
begin
  q <= << signal .top.g(1).t : bit >>;
end architecture;
entity top is
  port (d : in bit; q : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 1 generate
    signal t : bit;
  begin
    p : entity work.peer port map (d);
  end generate;
  a : entity work.same port map (q(0));
  b : entity work.same port map (q(1));
end architecture;
