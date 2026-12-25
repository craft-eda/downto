-- The choices of a case statement give each value of the expression once
-- and only once and no other (LRM 10.9): a value that no choice gives is
-- DT0438, one that two give DT0439, a choice outside the values DT0440. The
-- values are those of the subtype of an object, a type mark of a qualified
-- expression or conversion or the return type mark of a function, where it
-- is locally static, and of the base type of any other expression. A choice
-- that is a discrete range stands for its values, a null one for none. Each
-- faulty statement has a legal twin before it.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).process#1.two = 2
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   type work.p.state = range idle to stop
-- CHECK-NEXT:   subtype work.p.small = range 0 to 3
-- CHECK-NEXT: t.vhd:591..592: error[DT0438]: values load to run of the subtype state of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:765..766: error[DT0438]: value 2 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:893..898: error[DT0439]: value 2 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1006..1012: error[DT0440]: choice value 5 is not a value of the subtype small of the expression of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1137..1142: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1262..1271: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1393..1403: error[DT0438]: value 2 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1527..1537: error[DT0438]: value load of the subtype state of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1664..1669: error[DT0438]: value 0 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1684..1690: error[DT0440]: choice value 4 is not a value of the subtype small of the expression of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1832..1833: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1970..1971: error[DT0438]: values -9223372036854775808 to 2 of the type universal_integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:2142..2143: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type state is (idle, load, run, stop);
  subtype small is integer range 0 to 3;
  function next_of(s : state) return state;
  function level return small;
end package;
use work.p.all;
entity e is
  generic (g : natural := 3);
  port (s : in state; n : in small; w : in integer range 0 to g; i : in integer);
end entity;
architecture a of e is
begin
  process (all)
    constant two : integer := 2;
    variable v : natural;
  begin
    case s is
      when idle | load => v := 1;
      when run to stop => v := 2;
      when load downto stop => v := 3;
    end case;
    case s is
      when idle => v := 1;
      when stop => v := 2;
    end case;
    case n is
      when 0 to 1 => v := 1;
      when 3 downto two => v := 2;
    end case;
    case n is
      when 0 to 1 => v := 1;
      when 3 => v := 2;
    end case;
    case n is
      when 0 to two => v := 1;
      when 1 + 1 => v := 2;
      when others => v := 3;
    end case;
    case n is
      when small => v := 1;
      when 4 to 5 => v := 2;
    end case;
    case n + 0 is
      when 0 to 3 => v := 1;
      when others => v := 2;
    end case;
    case n + 0 is
      when 0 to 3 => v := 1;
    end case;
    case small'(i) is
      when small => v := 1;
    end case;
    case small'(i) is
      when 0 to 2 => v := 1;
    end case;
    case (small(i)) is
      when 0 to 3 => v := 1;
    end case;
    case (small(i)) is
      when 0 | 1 | 3 => v := 1;
    end case;
    case next_of(s) is
      when state => v := 1;
    end case;
    case next_of(s) is
      when idle | run | stop => v := 1;
    end case;
    case level is
      when small => v := 1;
    end case;
    case level is
      when 1 to 4 => v := 1;
    end case;
    case w is
      when integer'low to 1 => v := 1;
      when 2 to integer'high => v := 2;
    end case;
    case w is
      when 0 to 3 => v := 1;
    end case;
    case 3 is
      when 3 => v := 1;
      when others => v := 2;
    end case;
    case 3 is
      when 3 => v := 1;
    end case;
    for k in 0 to 1 loop
      case k is
        when 0 | 1 => v := 1;
        when others => v := 2;
      end case;
      case k is
        when 0 | 1 => v := 1;
      end case;
    end loop;
  end process;
end architecture;
