-- TO_BSTRING aliases TO_STRING for BIT_VECTOR (LRM 16.3); an explicit alias
-- of it names the same implicit operation.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.bin : implicit to_bstring of std.standard.bit_vector [std.standard.bit_vector return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias bin is to_bstring [bit_vector return string];
end;
