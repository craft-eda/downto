-- The 'LENGTH of an array type whose element is a subtype declared by
-- 'ELEMENT is classified globally static, not of unknown class (LRM 9.4.3);
-- an element of a signal is a signal (LRM 6.4.1), so as an attribute
-- prefix it may carry a globally static attribute (LRM 9.4.3), and the
-- 'LENGTH of an element of such a subtype is globally static (LRM 9.4.3).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.co entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.co(a) architecture t.vhd
-- CHECK-NEXT:   subtype word_t : subtype global
-- CHECK-NEXT:   104..118 w - 1 downto 0 : global
-- CHECK-NEXT:   104..109 w - 1 : global
-- CHECK-NEXT:   104..105 w : global
-- CHECK-NEXT:   108..109 1 : local
-- CHECK-NEXT:   117..118 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   subtype e : subtype global
-- CHECK-NEXT:   type arr : subtype global
-- CHECK-NEXT:   218..224 0 to 3 : local
-- CHECK-NEXT:   218..219 0 : local
-- CHECK-NEXT:   223..224 3 : local
-- CHECK-NEXT:   type rec : subtype global
-- CHECK-NEXT:   constant c_arr : global subtype local
-- CHECK-NEXT:   308..318 arr'length : global
-- CHECK-NEXT:   constant c_rec : global subtype local
-- CHECK-NEXT:   368..378 r.f'length : global
-- CHECK-NEXT:   368..371 r.f : none
-- CHECK-NEXT:   368..369 r : none
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity co is
  generic (w : positive := 4);
end;
architecture a of co is
  subtype word_t is bit_vector(w - 1 downto 0);
  type la is array (natural range <>) of word_t;
  subtype e is la'element;
  type arr is array (0 to 3) of e;
  type rec is record
    f : e;
  end record;
  constant c_arr : integer := arr'length;
  signal r : rec;
  constant c_rec : integer := r.f'length;
begin
end;
