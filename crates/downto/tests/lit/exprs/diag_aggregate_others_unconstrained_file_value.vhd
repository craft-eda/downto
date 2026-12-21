-- The implicit WRITE of a file of an unconstrained array type declares its
-- value parameter with that type mark (LRM 5.5.2), which has no index
-- constraint, so an aggregate with others has no index range as its actual
-- (LRM 9.3.3.3 a); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t entity t.vhd
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT: 106..116 write_mode : std.standard.file_open_kind via std.standard.write_mode
-- CHECK-NEXT: 120..128 "f1.bin" : std.standard.string
-- CHECK-NEXT: 142..167 write(f, (others => 'a')) : procedure via implicit write [work.t(a).ft, std.standard.string] of work.t(a).ft
-- CHECK-NEXT: 148..149 f : work.t(a).ft
-- CHECK-NEXT: 151..166 (others => 'a') : error
-- CHECK-NEXT: 162..165 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: t.vhd:151..166: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity t is end;
architecture a of t is
  type ft is file of string;
begin
  process
    file f : ft open write_mode is "f1.bin";
  begin
    write(f, (others => 'a'));
    wait;
  end process;
end;
