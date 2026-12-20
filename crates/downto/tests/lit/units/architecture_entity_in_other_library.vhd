-- An architecture belongs to its entity's library.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:35..40: error[DT0205]: architecture and entity must belong to the same library
-- FILE: e.vhd
library other;
architecture rtl of other.e is
begin
end;
