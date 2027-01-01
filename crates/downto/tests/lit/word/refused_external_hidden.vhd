-- A subprogram that a process declares and does not call is not in the design.
-- Where its text has an external name, every signal of the design can be what
-- it names, so all of them have an unknown source, in each unit (WS-2, WS-10,
-- WS-12, LRM 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal z : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of z: unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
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
begin
  u : entity work.leaf;
  q <= d;
  process (d)
    procedure never (v : in bit) is
    begin
      << signal .top.u.z : bit >> <= v;
    end procedure;
  begin
  end process;
end architecture;
