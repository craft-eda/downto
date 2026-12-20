-- WORK denotes the library of the file that names it: pkg2 in util depends on util.helper.
-- RUN: downto units util=pkg.vhd top.vhd | FileCheck %s
-- CHECK: util.helper package pkg.vhd:29..59
-- CHECK-NEXT: util.pkg package pkg.vhd:0..27
-- CHECK-NEXT: util.pkg2 package pkg.vhd:82..110
-- CHECK-NEXT: deps util.helper
-- CHECK-NEXT: work.top entity top.vhd:32..57
-- CHECK-NEXT: deps util.pkg
-- FILE: pkg.vhd
package pkg is
end package;

package helper is
end package;

use work.helper.all;
package pkg2 is
end package;
-- FILE: top.vhd
library util;
use util.pkg.all;
entity top is
end entity;
