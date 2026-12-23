-- A subtype declared by 'ELEMENT of an array type whose element subtype is
-- locally static is itself a locally static subtype, and so is the
-- element subtype of a constant of that array type: their 'LENGTH, also
-- through an object of such a subtype or written as a chain of attributes,
-- is a locally static case choice (LRM 9.4.2 f, 10.9, 16.2.3).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.el entity t.vhd
-- CHECK-NEXT: work.el(a) architecture t.vhd
-- CHECK-NEXT:   subtype lw : subtype local
-- CHECK-NEXT:   69..79 3 downto 0 : local
-- CHECK-NEXT:   69..70 3 : local
-- CHECK-NEXT:   78..79 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   subtype s2 : subtype local
-- CHECK-NEXT:   constant k : local subtype local
-- CHECK-NEXT:   176..180 x"0" : local
-- CHECK-NEXT:   constant m : local subtype local
-- CHECK-NEXT:   203..215 (x"1", x"2") : local
-- CHECK-NEXT:   204..208 x"1" : local
-- CHECK-NEXT:   210..214 x"2" : local
-- CHECK-NEXT:   261..262 0 : local
-- CHECK-NEXT:   281..282 n : none
-- CHECK-NEXT:   297..306 s2'length : local
-- CHECK-NEXT:   327..348 la'element'length + 1 : local
-- CHECK-NEXT:   327..344 la'element'length : local
-- CHECK-NEXT:   347..348 1 : local
-- CHECK-NEXT:   369..381 k'length + 2 : local
-- CHECK-NEXT:   369..377 k'length : local
-- CHECK-NEXT:   369..370 k : local
-- CHECK-NEXT:   380..381 2 : local
-- CHECK-NEXT:   402..422 m'element'length + 3 : local
-- CHECK-NEXT:   402..418 m'element'length : local
-- CHECK-NEXT:   421..422 3 : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity el is
end;
architecture a of el is
  subtype lw is bit_vector(3 downto 0);
  type la is array (natural range <>) of lw;
  subtype s2 is la'element;
  constant k : s2 := x"0";
  constant m : la := (x"1", x"2");
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when s2'length => null;
      when la'element'length + 1 => null;
      when k'length + 2 => null;
      when m'element'length + 3 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
