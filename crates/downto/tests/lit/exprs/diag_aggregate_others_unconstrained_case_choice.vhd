-- An aggregate with others has no index range as a case choice when the
-- subtype of the selector has no index constraint (LRM 9.3.3.3 j); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 139..140 s : std.standard.string
-- CHECK-NEXT: 155..170 (others => 'a') : error
-- CHECK-NEXT: 166..169 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: 181..182 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 212..213 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:155..170: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (s : string) return integer;
end;
package body p is
  function f (s : string) return integer is
  begin
    case s is
      when (others => 'a') => return 1;
      when others => return 0;
    end case;
  end;
end;
