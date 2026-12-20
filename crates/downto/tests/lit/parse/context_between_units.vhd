library a;
entity e is end;
use a.p.all;
entity f is end;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 11..27 Entity e
-- CHECK-NEXT: 41..57 Entity f
