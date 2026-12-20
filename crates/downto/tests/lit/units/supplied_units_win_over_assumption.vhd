-- Units the host supplies are found even in an assumed library.
-- RUN: downto units --assume-lib vendor vendor=fake.vhd e.vhd | FileCheck %s
-- CHECK: vendor.ram package
-- CHECK: work.e entity
-- CHECK-NEXT: deps vendor.ram
-- CHECK-NOT: external
-- FILE: fake.vhd
package ram is
end;
-- FILE: e.vhd
library vendor;
use vendor.ram.all;
entity e is
end;
