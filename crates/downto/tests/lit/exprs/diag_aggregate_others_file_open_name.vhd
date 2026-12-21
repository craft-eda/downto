-- FILE_OPEN declares its external name parameter as STRING (LRM 5.5.2),
-- which has no index constraint, so an aggregate with others has no index
-- range as its actual (LRM 9.3.3.3 a); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t entity t.vhd
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT: 117..158 file_open(h, (others => 'x'), write_mode) : procedure via implicit file_open [work.t(a).ft, std.standard.string, std.standard.file_open_kind] of work.t(a).ft
-- CHECK-NEXT: 127..128 h : work.t(a).ft
-- CHECK-NEXT: 130..145 (others => 'x') : error
-- CHECK-NEXT: 141..144 'x' : std.standard.character via std.standard.'x'
-- CHECK-NEXT: 147..157 write_mode : std.standard.file_open_kind via std.standard.write_mode
-- CHECK-NEXT: t.vhd:130..145: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined file_open have the base type of string, which has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity t is end;
architecture a of t is
  type ft is file of character;
begin
  process
    file h : ft;
  begin
    file_open(h, (others => 'x'), write_mode);
    wait;
  end process;
end;
