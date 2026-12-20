package body p is
  function f return integer is begin return 1;
end package body;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SubprogramBody@20..64
-- CHECK: End@65..68 end
-- CHECK-NEXT: Package@69..76 package
-- CHECK-NEXT: Body@77..81 body
-- CHECK: input.vhd:64..64: error[DT0101]: expected 'end' to close the subprogram
-- CHECK-NOT: error[
