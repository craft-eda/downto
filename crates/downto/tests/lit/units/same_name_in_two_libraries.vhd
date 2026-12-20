-- Equal names in different libraries do not clash.
-- RUN: downto units a=x.vhd b=y.vhd | FileCheck %s
-- CHECK: a.e entity x.vhd
-- CHECK-NEXT: b.e entity y.vhd
-- FILE: x.vhd
entity e is
end;
-- FILE: y.vhd
entity e is
end;
