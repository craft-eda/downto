package Types is end package TYPES;
package body Types is end package body;
library Lib, Aux;
use Lib.Types.all;
entity Chip is end;
architecture rtl of CHIP is begin end architecture RTL;
-- RUN: downto parse %s | FileCheck %s
-- CHECK: Package Types
-- CHECK-NEXT: PackageBody Types
-- CHECK-NOT: Architecture
-- CHECK-NEXT: Entity Chip
-- CHECK-NEXT: Architecture rtl
-- CHECK-SAME: of CHIP
