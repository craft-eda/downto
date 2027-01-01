-- A force or release by an external name is of the object: its unit has that it
-- is forced, and so has the unit with the name (WS-10, WS-12, LRM 8.7,
-- 10.5.2.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: s
-- CHECK-NEXT: sources of o: item 1, external in :top:u by :top, driving value forced; unresolved
-- CHECK-NEXT: sources of s: item 0, external in :top:u by :top, effective value forced; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:o : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => q
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (force) at t.vhd:{{[0-9.]+}}: a signal is forced or released (LRM 10.5.2.1)
-- CHECK-NEXT: without item: :top:u:s, :top:u:o
-- CHECK-NEXT: sources of q: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of :top:u:s: process 0, effective value forced; unresolved
-- CHECK-NEXT: sources of :top:u:o: process 0, driving value forced; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0704]: the drivers of :top:u:s and other signals have no items: a signal is forced or released (LRM 10.5.2.1) (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
  signal s : bit;
begin
  s <= i;
  o <= s;
end architecture;
entity top is
  port (d, en : in bit; q : out bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d, q);
  process (en) begin
    if en = '1' then
      << signal .top.u.s : bit >> <= force '1';
      << signal .top.u.o : bit >> <= force '0';
    else
      << signal .top.u.s : bit >> <= release;
    end if;
  end process;
end architecture;
