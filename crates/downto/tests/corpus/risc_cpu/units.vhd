library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.isa_pkg.all;

entity alu is
  generic (WIDTH : positive := XLEN);
  port (
    a, b : in  std_ulogic_vector(WIDTH - 1 downto 0);
    func : in  alu_func;
    y    : out std_ulogic_vector(WIDTH - 1 downto 0);
    zero : out std_ulogic
  );
end entity alu;

architecture rtl of alu is
  constant SHAMT_BITS : natural := clog2(WIDTH);
  signal result : std_ulogic_vector(WIDTH - 1 downto 0);
begin
  compute : process (all) is
    variable amount : natural;
  begin
    amount := to_integer(unsigned(b(SHAMT_BITS - 1 downto 0)));
    case func is
      when F_ADD => result <= std_ulogic_vector(unsigned(a) + unsigned(b));
      when F_SUB => result <= std_ulogic_vector(unsigned(a) - unsigned(b));
      when F_AND => result <= a and b;
      when F_OR  => result <= a or b;
      when F_XOR => result <= a xor b;
      when F_SLL => result <= std_ulogic_vector(shift_left(unsigned(a), amount));
      when F_SRL => result <= std_ulogic_vector(shift_right(unsigned(a), amount));
      when F_SLT =>
        result <= (others => '0');
        if signed(a) < signed(b) then
          result(0) <= '1';
        end if;
    end case;
  end process compute;

  y    <= result;
  zero <= nor result;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity regfile is
  generic (
    WIDTH : positive;
    DEPTH : positive
  );
  port (
    clk      : in  std_ulogic;
    ra1, ra2 : in  natural range 0 to DEPTH - 1;
    rd1, rd2 : out std_ulogic_vector(WIDTH - 1 downto 0);
    we       : in  std_ulogic;
    wa       : in  natural range 0 to DEPTH - 1;
    wd       : in  std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity regfile;

architecture rtl of regfile is
  subtype cell is std_ulogic_vector(WIDTH - 1 downto 0);
  type reg_array is array (0 to DEPTH - 1) of cell;
  constant ZERO : cell := (others => '0');
  signal regs : reg_array := (others => ZERO);

  function read_port(r : reg_array; a : natural; we : std_ulogic; wa : natural; wd : cell) return cell is
  begin
    if a = 0 then
      return ZERO;
    elsif we = '1' and wa = a then
      return wd;
    else
      return r(a);
    end if;
  end function read_port;
begin
  write : process (clk) is
  begin
    if rising_edge(clk) then
      if we = '1' and wa /= 0 then
        regs(wa) <= wd;
      end if;
    end if;
  end process write;

  rd1 <= read_port(regs, ra1, we, wa, wd);
  rd2 <= read_port(regs, ra2, we, wa, wd);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.isa_pkg.all;

entity decoder is
  port (
    raw      : in  word;
    inst     : out instruction;
    uses_rs2 : out boolean
  );
end entity decoder;

architecture rtl of decoder is
  signal decoded : instruction;
begin
  decoded  <= decode(raw);
  inst     <= decoded;
  uses_rs2 <= reads_rs2(decoded);
end architecture rtl;
