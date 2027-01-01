-- A process waits for the signals in the index expressions of a prefix, so an
-- assignment that reads an element of a record in an array is combinational
-- (WS-5, LRM 10.2, decision 0073).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process element in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(i).d
-- CHECK-NEXT: process every in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(i).d
-- CHECK-NEXT: process indexed in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign q(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(i).s(j)
-- CHECK-NEXT: process slice in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign y : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (row(i)(3 downto 1) & mem(j).s(k)) as type 4
-- CHECK-NEXT: process nested in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign q(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(mem(i).k).d
-- CHECK-NEXT: process actual in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign q(4) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(j).d
-- CHECK-NEXT: process called in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign q(5) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(i).d
-- CHECK-NEXT: process asserted in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK: process length in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign n : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 4
-- CHECK-NEXT: process both in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign q(6) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (i = 1): ((mem(i).d and expr 48.d) and expr 48.s(0)), else c
-- CHECK-NEXT: process external in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: assign q(7) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: mem(k).d
-- CHECK-NEXT: process target in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a target with an index that is not static is not lowered by this version of the stage
-- CHECK-NEXT: without item: z
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 4, item 5, item 6, item 8, item 9; unresolved
-- CHECK-NEXT: sources of y: item 3; unresolved
-- CHECK-NEXT: sources of n: item 7; unresolved
-- CHECK-NEXT: sources of z: process 11; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process target has no items: a target with an index that is not static is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (i, j, k, l : in integer range 0 to 3; c : in bit; q : out bit_vector(0 to 7);
        y : out bit_vector(3 downto 0); n : out integer; z : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
  type rec is record d : bit; s : bit_vector(3 downto 0); k : integer range 0 to 3; end record;
  type recs is array (0 to 3) of rec;
  type rows is array (0 to 3) of bit_vector(3 downto 0);
  signal mem : recs;
  signal row : rows;
  alias other : recs is mem;
  function pass(b : bit) return bit is begin return b; end function;
  procedure copy(b : in bit; signal o : out bit) is begin o <= b; end procedure;
begin
  element : q(0) <= mem(i).d;
  every : process (all) begin q(1) <= mem(i).d; end process;
  -- The text has each index of an indexed name.
  indexed : q(2) <= mem(i).s(j);
  slice : y <= row(i)(3 downto 1) & mem(j).s(k);
  nested : q(3) <= mem(mem(i).k).d;
  actual : q(4) <= pass(other(j).d);
  called : copy(mem(i).d, q(5));
  asserted : assert mem(i).d = '0';
  -- Only the index range of the prefix is looked at.
  length : n <= mem(i).s'length;
  -- The set has i by the condition, and j once.
  both : q(6) <= mem(i).d and mem(j).d and mem(j).s(0) when i = 1 else c;
  external : q(7) <= << signal mem : recs >>(k).d;
  target : z(mem(l).k mod 2) <= c;
end architecture;
