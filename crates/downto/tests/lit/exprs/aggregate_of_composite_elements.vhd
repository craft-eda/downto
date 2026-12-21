-- An aggregate of composite elements. A positional aggregate value fits
-- both the element type and the type of the aggregate (LRM 9.3.3.3), which
-- the text rejects as two interpretations (LRM 9.3.3.1, 12.5 d, 12.5), and
-- an aggregate with others as an element is in no context 9.3.3.3 lists;
-- downto accepts both as deliberate deviations (decision 0020), typing
-- the value as an element, as both reference tools do. String and bit
-- string literals are elements.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 77..83 0 to 2 : std.standard.integer range
-- CHECK-NEXT: 77..78 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 82..83 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 106..116 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 106..107 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 115..116 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 142..173 ((others => '0'), x"A", "01Z-") : work.p.mem
-- CHECK-NEXT: 143..158 (others => '0') : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 154..157 '0' : ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- CHECK-NEXT: 160..164 x"A" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 166..172 "01Z-" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 198..225 (others => (others => 'U')) : work.p.mem
-- CHECK-NEXT: 209..224 (others => 'U') : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 220..223 'U' : ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'U'
-- CHECK-NEXT: 280..290 1 downto 0 : std.standard.integer range
-- CHECK-NEXT: 280..281 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 289..290 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 330..336 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 330..331 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 335..336 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 372..412 (("00", "11"), (hi => "01", lo => "10")) : work.p.pairs
-- CHECK-NEXT: 373..385 ("00", "11") : work.p.pair
-- CHECK-NEXT: 374..378 "00" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 380..384 "11" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 387..411 (hi => "01", lo => "10") : work.p.pair
-- CHECK-NEXT: 394..398 "01" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NEXT: 406..410 "10" : ieee.std_logic_1164.std_ulogic_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type mem is array (0 to 2) of std_ulogic_vector(3 downto 0);
  constant m1 : mem := ((others => '0'), x"A", "01Z-");
  constant m2 : mem := (others => (others => 'U'));
  type pair is record
    lo, hi : std_ulogic_vector(1 downto 0);
  end record;
  type pairs is array (0 to 1) of pair;
  constant p1 : pairs := (("00", "11"), (hi => "01", lo => "10"));
end;
