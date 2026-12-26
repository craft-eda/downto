-- A statement is unknown as a whole where its severity or its pulse rejection
-- limit has no type, and says so with the error of that part (DS-12, LRM 10.3,
-- 10.4, 10.5.2.1).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 1: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: absent is not declared
-- CHECK-NEXT: unknown 2: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nowhere is not declared
-- CHECK-NEXT: unknown 3: what the assertion does: error, DT0206 at t.vhd:{{[0-9.]+}}: gone is not declared
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port q : out type 0, unresolved at
-- CHECK-NEXT: process p in block 0: process on list a at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: process in block 0: assertion on unknown 3 at
-- CHECK-NEXT: unknown 3
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: absent is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nowhere is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: gone is not declared
-- FILE: t.vhd
entity top is
  port (a : in bit; q : out bit);
end entity;
architecture rtl of top is
begin
  p : process (a)
  begin
    assert a = '1' report "low" severity missing;
    report "ran" severity absent;
    q <= reject nowhere inertial a after 2 ns;
  end process;
  assert a = '1' severity gone;
end architecture;
