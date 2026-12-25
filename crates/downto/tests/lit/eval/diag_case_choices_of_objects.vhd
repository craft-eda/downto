-- What is the name of an object, and so has a subtype whose values the
-- choices give (LRM 10.9): the signal 'DELAYED, with the subtype of its
-- prefix (16.2.4), and an external name (8.7). An element or a slice of the
-- result of a function is no object (6.4.1): its choices give the values of
-- the type, or have one length. What an access value designates is one.
-- Of an alias of 'DELAYED the subtype is not known, so only repeated values
-- are reported. A choice without a value leaves unknown what is missing; an element
-- outside the element subtype makes a choice one of no value.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).later : deferred (attribute)
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   subtype work.p.small = range 0 to 3
-- CHECK-NEXT:   subtype work.p.binary = range '0' to '1'
-- CHECK-NEXT:   type work.p.digits = array (<>)
-- CHECK-NEXT:   constant work.p.none = 0
-- CHECK-NEXT: t.vhd:793..808: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:948..976: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1135..1182: error[DT0438]: value 3 of the subtype integer range 0 to 3 of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1300..1306: error[DT0440]: choice value 4 is not a value of the subtype integer range 0 to 3 of the expression of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1451..1457: error[DT0439]: value 2 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1583..1589: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1806..1809: error[DT0441]: this choice has 1 elements and the first choice 2; the choices of a case statement have one length (LRM 10.9)
-- CHECK-NEXT: t.vhd:1931..1934: error[DT0438]: value 0 of the subtype small of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:2030..2038: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:2116..2123: error[DT0386]: this choice is only globally static, as h is a generic: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:2203..2209: error[DT0439]: value 1 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:2293..2299: error[DT0439]: value 1 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:2322..2328: error[DT0439]: value 5 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:2435..2439: error[DT0440]: this choice has an element outside the element subtype binary, so it is no value of the subtype of the expression of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:2503..2512: warning[DT0441]: the value of this expression has 1 elements and the choices 2: executing this case statement is an error (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype small is integer range 0 to 3;
  type rec is record
    m : small;
    v : bit_vector(3 downto 0);
  end record;
  subtype binary is character range '0' to '1';
  type digits is array (natural range <>) of binary;
  type ptr is access rec;
  function f(n : natural) return rec;
  constant none : natural := 0;
end package;
use work.p.all;
entity e is
  generic (g : small := 3; h : bit := '0');
  port (n : in small; b : in bit_vector(1 downto 0); d : in digits(1 to 2));
end entity;
architecture a of e is
  signal here : small;
  alias later is n'delayed;
begin
  process (all)
    variable v : natural;
    impure function q return ptr is
    begin
      return null;
    end function;
  begin
    case n'delayed is
      when small => v := 1;
    end case;
    case n'delayed(1 ns) is
      when 0 to 2 => v := 1;
    end case;
    case << signal .e.here : small >> is
      when 0 to 3 => v := 1;
    end case;
    case << signal .e.here : small >> is
      when 0 to 2 => v := 1;
    end case;
    case << signal .e.here : integer range 0 to 2 + 1 >> is
      when 0 to 3 => v := 1;
    end case;
    case << signal .e.here : integer range 0 to 2 + 1 >> is
      when 0 to 2 => v := 1;
    end case;
    case << signal .e.here : integer range 0 to 2 + 1 >> is
      when 0 to 4 => v := 1;
    end case;
    case later is
      when 0 to 2 => v := 1;
    end case;
    case later is
      when 0 to 2 => v := 1;
      when 2 to 3 => v := 2;
    end case;
    case f(1).m is
      when 0 to 3 => v := 1;
      when others => v := 2;
    end case;
    case f(1).m is
      when 0 to 3 => v := 1;
    end case;
    case f(1).v(1 downto 0) is
      when "00" => v := 1;
      when others => v := 2;
    end case;
    case f(1).v(1 downto 0) is
      when "00" => v := 1;
      when "0" => v := 2;
      when others => v := 3;
    end case;
    case q.m is
      when small => v := 1;
    end case;
    case q.m is
      when 1 to 3 => v := 1;
    end case;
    case n is
      when 0 => v := 1;
      when 1 / none => v := 2;
    end case;
    case b is
      when "00" => v := 1;
      when '0' & h => v := 2;
    end case;
    case n is
      when 0 to 3 => v := 1;
      when 1 to 2 => v := 2;
    end case;
    case n + 0 is
      when 0 to 6 => v := 1;
      when 1 to 2 => v := 2;
      when 5 to 9 => v := 3;
      when others => v := 4;
    end case;
    case d is
      when "00" => v := 1;
      when "0a" => v := 2;
      when others => v := 3;
    end case;
    case b(1) & "" is
      when "00" => v := 1;
      when others => v := 2;
    end case;
  end process;
end architecture;
