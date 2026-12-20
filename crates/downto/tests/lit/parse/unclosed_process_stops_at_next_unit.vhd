architecture a of e is
begin
  process begin
    wait;
end;
entity next_one is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK-NOT: Architecture
-- CHECK: 60..83 Entity next_one
-- CHECK: input.vhd:31..38: error[DT0101]: construct is not closed before the end of the region
-- CHECK-NOT: error
