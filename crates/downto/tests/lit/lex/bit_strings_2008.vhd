-- RUN: downto lex %s | FileCheck %s
-- Signed and unsigned specifiers, length prefixes and metavalues.
signal s1 : std_logic_vector(11 downto 0) := 12X"F-";
signal s2 : unsigned(6 downto 0) := 7UO"77";
signal s3 : signed(7 downto 0) := 8SX"F";
signal s4 : std_logic_vector(7 downto 0) := UB"0000_ZZZZ";
signal s5 : std_logic_vector(3 downto 0) := SB"UX01";
signal s6 : std_logic_vector(15 downto 0) := 1_6ux"abcd";
signal s7 : std_logic_vector(5 downto 0) := so"7_7";
-- CHECK: BitStringLiteral 12X"F-"
-- CHECK: BitStringLiteral 7UO"77"
-- CHECK: BitStringLiteral 8SX"F"
-- CHECK: BitStringLiteral UB"0000_ZZZZ"
-- CHECK: BitStringLiteral SB"UX01"
-- CHECK: BitStringLiteral 1_6ux"abcd"
-- CHECK: BitStringLiteral so"7_7"
-- CHECK-NEXT: Semicolon ;
