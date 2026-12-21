-- An aggregate with others takes its index range from a context of a
-- constrained array subtype: the formal of an actual, fully constrained also in its element, the result of a
-- function, the target of an assignment, a slice target, the subtype of
-- an attribute and the subtype of a case selector (LRM 9.3.3.3 a, d, e, h,
-- j); both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 958..964 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 958..959 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 963..964 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 1022..1037 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 1033..1036 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: 40..46 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 40..41 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 45..46 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 72..78 1 to 2 : std.standard.integer range
-- CHECK-NEXT: 72..73 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 77..78 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 200..206 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 200..201 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 205..206 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 208..214 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 208..209 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 213..214 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 424..430 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 424..425 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 429..430 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 432..438 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 432..433 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 437..438 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 548..566 r((others => '0')) : procedure via work.p.r
-- CHECK-NEXT: 550..565 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 561..564 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 572..594 m2((others => "0000")) : procedure via work.p.m2
-- CHECK-NEXT: 575..593 (others => "0000") : work.p.mem
-- CHECK-NEXT: 586..592 "0000" : std.standard.bit_vector
-- CHECK-NEXT: 600..609 v(0 to 1) : std.standard.bit_vector slice
-- CHECK-NEXT: 600..601 v : std.standard.bit_vector
-- CHECK-NEXT: 602..608 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 602..603 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 607..608 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 613..628 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 624..627 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 634..635 x : std.standard.bit_vector
-- CHECK-NEXT: 639..654 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 650..653 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 660..663 y.a : std.standard.bit_vector element a
-- CHECK-NEXT: 660..661 y : work.p.rec
-- CHECK-NEXT: 667..682 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 678..681 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 736..751 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 747..750 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 817..818 s : std.standard.string
-- CHECK-NEXT: 833..848 (others => 'a') : std.standard.string
-- CHECK-NEXT: 844..847 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: 859..860 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 890..891 0 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype w4 is bit_vector(0 to 3);
  subtype s2 is string(1 to 2);
  type rec is record a : w4; end record;
  type mem is array (natural range <>) of bit_vector;
  procedure m2 (v : mem(0 to 1)(0 to 3));
  procedure r (v : w4);
  procedure q (v : out bit_vector);
  function f return w4;
  function g (s : s2) return integer;
end;
package body p is
  procedure r (v : w4) is begin end;
  procedure m2 (v : mem(0 to 1)(0 to 3)) is begin end;
  procedure q (v : out bit_vector) is
    variable x : w4;
    variable y : rec;
  begin
    r((others => '0'));
    m2((others => "0000"));
    v(0 to 1) := (others => '0');
    x := (others => '1');
    y.a := (others => '1');
  end;
  function f return w4 is
  begin
    return (others => '0');
  end;
  function g (s : s2) return integer is
  begin
    case s is
      when (others => 'a') => return 1;
      when others => return 0;
    end case;
  end;
end;
entity e is
  subtype w4 is bit_vector(0 to 3);
  attribute pat : w4;
  attribute pat of e : entity is (others => '1');
end;
