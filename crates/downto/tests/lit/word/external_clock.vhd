-- A clock and an asynchronous reset by external names. That a clock is driven
-- in the design is known from the unit of the object, and a source there by an
-- external name counts (WS-7, WS-10, WS-11, LRM 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.gate(rtl)
-- CHECK: port en : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:clk : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:gated : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:gated : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (global 0 and en)
-- CHECK-NEXT: sources of :top:gated: item 0; unresolved
-- CHECK: unit 1: work.core(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:gated : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:rst : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:clk : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (global 1 = '1'): '0'
-- CHECK-NEXT: rising global 0 from '0' to '1' driven by an item: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising global 2 from '0' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of r: item 1; unresolved
-- CHECK: unit 2: work.top(rtl)
-- CHECK: port clk : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port rst : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal gated : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance g in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => en
-- CHECK-NEXT: instance c in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => q
-- CHECK-NEXT: port 2 => r
-- CHECK-NEXT: sources of q: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of r: instance 1 connection 2; unresolved
-- CHECK-NEXT: sources of gated: external in :top by :top:g; unresolved
-- FILE: t.vhd
entity core is
  port (d : in bit; q, r : out bit);
end entity;
architecture rtl of core is
begin
  process (<< signal .top.gated : bit >>, << signal .top.rst : bit >>) begin
    if << signal .top.rst : bit >> = '1' then
      q <= '0';
    elsif << signal .top.gated : bit >>'event and << signal .top.gated : bit >> = '1' then
      q <= d;
    end if;
  end process;
  process (<< signal .top.clk : bit >>)
    alias c is << signal .top.clk : bit >>;
  begin
    if c'event and c = '1' then
      r <= d;
    end if;
  end process;
end architecture;
entity gate is
  port (en : in bit);
end entity;
architecture rtl of gate is
begin
  << signal .top.gated : bit >> <= << signal .top.clk : bit >> and en;
end architecture;
entity top is
  port (clk, rst, en, d : in bit; q, r : out bit);
end entity;
architecture rtl of top is
  signal gated : bit;
begin
  g : entity work.gate port map (en);
  c : entity work.core port map (d, q, r);
end architecture;
