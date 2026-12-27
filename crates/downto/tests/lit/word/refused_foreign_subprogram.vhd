-- A subprogram with the attribute FOREIGN can read the activity of a signal that
-- it is given, and of no other (WS-2, LRM 20.1, 20.4.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of s (LRM 20.4.2, 20.5)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a process statement is not lowered by this version of the stage
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: what has the attribute FOREIGN can read the activity of s (LRM 20.4.2, 20.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the process has no items: a process statement is not lowered by this version of the stage (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (a : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
  procedure look(signal x : in bit) is
  begin
  end procedure;
  attribute foreign of look : procedure is "look";
  procedure pass(signal x : in bit) is
  begin
    look(x);
  end procedure;
begin
  s <= a;
  t <= a;
  process (a) begin pass(s); end process;
end architecture;
