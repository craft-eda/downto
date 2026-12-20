-- `open` leaves an index unconstrained (LRM 5.3.2.2).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.mat : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.bit_vector
-- CHECK-NEXT: implicit "=" [work.p.mat, work.p.mat return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.mat, work.p.mat return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.mat, work.p.mat return work.p.mat]
-- CHECK-NEXT: implicit "&" [work.p.mat, std.standard.bit_vector return work.p.mat]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, work.p.mat return work.p.mat]
-- CHECK-NEXT: implicit "&" [std.standard.bit_vector, std.standard.bit_vector return work.p.mat]
-- CHECK-NEXT: subtype work.p.rows8 : work.p.mat(open)(7 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mat is array (natural range <>) of bit_vector;
  subtype rows8 is mat(open)(7 downto 0);
end;
