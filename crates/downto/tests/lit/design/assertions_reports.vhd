-- Assertion and report statements: the condition, the message and the
-- severity as written, and none where the source gives none (DS-9, LRM
-- 10.3, 10.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0: process on list a, n at
-- CHECK-NEXT: assert (n > 0) : type 4
-- CHECK-NEXT: named: assert (?? a) : type 4 report "a is low" (1 to 8)
-- CHECK-NEXT: assert (n < 5) : type 4 severity note
-- CHECK-NEXT: assert false report ("n is " (1 to 5) & type 1'image(n)) : type 10 severity level
-- CHECK-NEXT: report "seen" (1 to 4)
-- CHECK-NEXT: told: report ("a" (1 to 1) & type 0'image(a)) : type 10 severity warning
-- FILE: t.vhd
entity top is
  port (a : in bit; n : in integer; level : in severity_level);
end entity;
architecture rtl of top is
begin
  process (a, n)
  begin
    assert n > 0;
    named : assert a report "a is low";
    assert n < 5 severity note;
    assert false report "n is " & integer'image(n) severity level;
    report "seen";
    told : report "a" & bit'image(a) severity warning;
  end process;
end architecture;
