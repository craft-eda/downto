-- Under --strict, an array aggregate with others enclosed in parentheses
-- is DT0906 in each place where LRM 9.3.3.3 would let the aggregate itself
-- determine its index range: the initial value of a constant (f), at any
-- depth of parentheses, the operand of a qualified expression inside its
-- own parentheses (i), an attribute value (h), an assigned value (e), an
-- actual (a), a function result (d), a generic and a port default (b, c),
-- the initial value of a signal (g) and a case choice (j). The list names
-- the aggregate as the expression, and a parenthesised expression is none
-- of these places.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.p(body).f.v : work.p.word (base std.standard.bit_vector)
-- CHECK-NEXT: t.vhd:122..137: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:166..181: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:216..231: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:332..347: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:453..468: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:483..498: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:514..529: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:597..612: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:641..656: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:710..725: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:742..757: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NEXT: t.vhd:827..842: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype word is bit_vector(0 to 3);
  type grid is array (0 to 1, 0 to 1) of bit;
  constant c1 : word := ((others => '0'));
  constant c2 : word := (((others => '1')));
  constant c3 : word := word'(((others => '0')));
  function f (w : word) return word;
  attribute tag : word;
  attribute tag of f : function is ((others => '1'));
end;
package body p is
  function f (w : word) return word is
    variable v : word;
  begin
    v := ((others => '1'));
    v := f(((others => '0')));
    return ((others => '0'));
  end;
end;
use work.p.all;
entity e is
  generic (gw : word := ((others => '0')));
  port (pw : in word := ((others => '0')));
end;
architecture a of e is
  signal s : word := ((others => '0'));
begin
  s <= ((others => '1'));
  process
    variable c : word;
  begin
    case c is
      when ((others => '0')) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
