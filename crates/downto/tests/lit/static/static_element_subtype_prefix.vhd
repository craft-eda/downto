-- The attributes of a subtype declared by 'ELEMENT are globally static where
-- the element subtype depends on a generic (LRM 9.4.3), not of unknown class.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.el entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.el(a) architecture t.vhd
-- CHECK-NEXT:   subtype word_t : subtype global
-- CHECK-NEXT:   104..118 w - 1 downto 0 : global
-- CHECK-NEXT:   104..109 w - 1 : global
-- CHECK-NEXT:   104..105 w : global
-- CHECK-NEXT:   108..109 1 : local
-- CHECK-NEXT:   117..118 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   subtype e : subtype unknown
-- CHECK-NEXT:   constant c_len : global subtype local
-- CHECK-NEXT:   227..235 e'length : global
-- CHECK-NEXT:   constant c_high : global subtype local
-- CHECK-NEXT:   268..274 e'high : global
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity el is
  generic (w : positive := 4);
end;
architecture a of el is
  subtype word_t is bit_vector(w - 1 downto 0);
  type la is array (natural range <>) of word_t;
  subtype e is la'element;
  constant c_len : integer := e'length;
  constant c_high : integer := e'high;
begin
end;
