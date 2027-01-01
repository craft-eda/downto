-- The characters of an external name in a comment or a string are none. No source
-- has one here, so the subprogram that the process does not call can drive signals
-- of its own unit alone, and `z` has no unknown source (WS-2, WS-10, WS-11, LRM
-- 8.7, 15.7, 15.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal z : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant text : type 3 = "<< signal .top.u.z : bit >>" (1 to 27) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage
-- CHECK-NEXT: sources of d: unknown; unresolved
-- CHECK-NEXT: sources of q: item 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: a process that declares a subprogram with an assignment to a signal or a call of a procedure and does not call it is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal z : bit;
begin
end architecture;
entity top is
  port (d : in bit; q : out bit);
end entity;
architecture rtl of top is
  constant text : string := "<< signal .top.u.z : bit >>";
begin
  -- << signal .top.u.z : bit >> <= d;
  u : entity work.leaf;
  q <= d;
  process (d)
    procedure never (signal s : out bit) is
    begin
      s <= d;
    end procedure;
  begin
  end process;
end architecture;
