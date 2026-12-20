library a, b;
use a.p.all;
use b.q.all;
entity e is end;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: 40..56 Entity e
