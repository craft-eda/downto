-- A context declaration has no implicit context items, so it reaches nothing.
-- RUN: downto units ctx.vhd | FileCheck %s
-- CHECK-NOT: bundled
-- CHECK: work.ctx context ctx.vhd:0..27
-- CHECK-NEXT: order work.ctx
-- CHECK-NOT: {{[a-z]+}}
-- FILE: ctx.vhd
context ctx is
end context;
