-- A plain subtype of a subtype declared by 'ELEMENT or 'SUBTYPE keeps the
-- globally static attributes of the subtype it names (LRM 9.4.3).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.pl entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.pl(a) architecture t.vhd
-- CHECK-NEXT:   subtype word_t : subtype global
-- CHECK-NEXT:   104..118 w - 1 downto 0 : global
-- CHECK-NEXT:   104..109 w - 1 : global
-- CHECK-NEXT:   104..105 w : global
-- CHECK-NEXT:   108..109 1 : local
-- CHECK-NEXT:   117..118 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   196..210 w - 1 downto 0 : global
-- CHECK-NEXT:   196..201 w - 1 : global
-- CHECK-NEXT:   196..197 w : global
-- CHECK-NEXT:   200..201 1 : local
-- CHECK-NEXT:   209..210 0 : local
-- CHECK-NEXT:   subtype e : subtype unknown
-- CHECK-NEXT:   subtype pe : subtype unknown
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   subtype ps : subtype unknown
-- CHECK-NEXT:   constant c_e : global subtype local
-- CHECK-NEXT:   334..343 pe'length : global
-- CHECK-NEXT:   constant c_s : global subtype local
-- CHECK-NEXT:   373..382 ps'length : global
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity pl is
  generic (w : positive := 4);
end;
architecture a of pl is
  subtype word_t is bit_vector(w - 1 downto 0);
  type la is array (natural range <>) of word_t;
  signal sig : bit_vector(w - 1 downto 0);
  subtype e is la'element;
  subtype pe is e;
  subtype s is sig'subtype;
  subtype ps is s;
  constant c_e : integer := pe'length;
  constant c_s : integer := ps'length;
begin
end;
