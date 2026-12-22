-- The attributes of a subtype declared by 'SUBTYPE of a signal whose
-- subtype depends on a generic are globally static (LRM 9.4.3).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sa entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.sa(a) architecture t.vhd
-- CHECK-NEXT:   99..113 w - 1 downto 0 : global
-- CHECK-NEXT:   99..104 w - 1 : global
-- CHECK-NEXT:   99..100 w : global
-- CHECK-NEXT:   103..104 1 : local
-- CHECK-NEXT:   112..113 0 : local
-- CHECK-NEXT:   subtype s : subtype unknown
-- CHECK-NEXT:   constant c_len : global subtype local
-- CHECK-NEXT:   174..182 s'length : global
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity sa is
  generic (w : positive := 4);
end;
architecture a of sa is
  signal sig : bit_vector(w - 1 downto 0);
  subtype s is sig'subtype;
  constant c_len : integer := s'length;
begin
end;
