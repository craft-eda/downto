-- Units sort by library, then name, not by file or position.
-- RUN: downto units b=x.vhd a=y.vhd | FileCheck %s
-- CHECK: a.mid entity
-- CHECK-NEXT: b.alpha entity
-- CHECK-NEXT: b.zeta entity
-- CHECK-NEXT: order a.mid
-- CHECK-NEXT: order b.alpha
-- CHECK-NEXT: order b.zeta
-- FILE: x.vhd
entity zeta is
end entity;
entity alpha is
end entity;
-- FILE: y.vhd
entity mid is
end entity;
