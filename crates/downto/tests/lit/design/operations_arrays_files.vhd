-- The concatenations of an array type, told apart by their operands and
-- result, and the predefined functions and procedures of scalar, array and
-- file types (DS-11, LRM 5.2.6, 5.3.2.4, 5.5.2, 9.2.5). For BIT_VECTOR
-- TO_BSTRING and TO_BINARY_STRING are aliases of TO_STRING, TO_OCTAL_STRING is
-- one of TO_OSTRING and TO_HEX_STRING one of TO_HSTRING: the design names the
-- operation, also where an alias of the user names such an alias (LRM 5.3.2.4,
-- 6.6.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: v1 <= (a & b) as type {{[0-9]+}}
-- CHECK: m1 <= (v & w) : type {{[0-9]+}}
-- CHECK: m2 <= (m1(0 to 0) & w) : type {{[0-9]+}}
-- CHECK: m3 <= (m1(0 to 0) & m1(1 to 1)) : type {{[0-9]+}}
-- CHECK: i1 <= minimum(i, j) : type {{[0-9]+}}
-- CHECK: v2 <= maximum(v, w) as type {{[0-9]+}}
-- CHECK: b1 <= maximum(v) : type {{[0-9]+}}
-- CHECK: call file_open(f, "n.bin" (1 to 5), read_mode)
-- CHECK: while (not endfile(f)) : type {{[0-9]+}} loop
-- CHECK: call read(f, n)
-- CHECK: call file_close(f)
-- CHECK: report ((to_string(n) & to_string(t, 1000000 fs)) & to_hstring(v)) : type {{[0-9]+}}
-- CHECK: report (to_string(v) & to_string(v)) : type {{[0-9]+}}
-- CHECK: report ((to_ostring(v) & to_hstring(v)) & to_hstring(v)) : type {{[0-9]+}}
-- FILE: t.vhd
entity top is
  port (a, b : in bit; v, w : in bit_vector(1 downto 0); i, j : in integer; t : in time);
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  signal m1, m2, m3 : words(0 to 1);
  signal v1, v2 : bit_vector(1 downto 0);
  signal i1 : integer;
  signal b1 : bit;
  alias hex is to_hex_string [bit_vector return string];
begin
  v1 <= a & b;
  m1 <= v & w;
  m2 <= m1(0 to 0) & w;
  m3 <= m1(0 to 0) & m1(1 to 1);
  i1 <= minimum(i, j);
  v2 <= maximum(v, w);
  b1 <= maximum(v);
  process
    type numbers is file of integer;
    file f : numbers;
    variable n : integer;
  begin
    file_open(f, "n.bin");
    while not endfile(f) loop
      read(f, n);
    end loop;
    file_close(f);
    report to_string(n) & to_string(t, ns) & to_hstring(v);
    report to_bstring(v) & to_binary_string(v);
    report to_octal_string(v) & to_hex_string(v) & hex(v);
    wait;
  end process;
end architecture;
