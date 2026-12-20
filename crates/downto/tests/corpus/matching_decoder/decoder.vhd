library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library isa;
use isa.isa_pkg.all;

entity decoder is
  generic (XLEN : positive := 32);
  port (
    clk        : in  std_ulogic;
    stall      : in  std_ulogic;
    instr      : in  std_ulogic_vector(31 downto 0);
    ctrl       : out ctrl_t;
    imm        : out std_ulogic_vector(XLEN - 1 downto 0);
    rd_is_zero : out std_ulogic;
    hazard     : out std_ulogic;
    parity_err : out std_ulogic
  );
end entity decoder;

architecture rtl of decoder is
  alias opcode : std_ulogic_vector(6 downto 0) is instr(6 downto 0);
  alias rd     : std_ulogic_vector(4 downto 0) is instr(11 downto 7);
  alias funct3 : std_ulogic_vector(2 downto 0) is instr(14 downto 12);
  alias rs1    : std_ulogic_vector(4 downto 0) is instr(19 downto 15);
  alias rs2    : std_ulogic_vector(4 downto 0) is instr(24 downto 20);
  signal last_rd    : std_ulogic_vector(4 downto 0) := (others => '0');
  signal last_write : std_ulogic := '0';
begin
  assert XLEN >= 32 report "decoder expects XLEN >= 32" severity failure;

  rd_is_zero <= nor rd;
  parity_err <= xor instr;
  hazard <= last_write and not (nor last_rd) and ((rs1 ?= last_rd) or (rs2 ?= last_rd));

  decode : process (all) is
    variable c : ctrl_t;
  begin
    c := NOP_CTRL;
    c.class := classify(opcode);
    case c.class is
      when op_alu =>
        c.alu_fn := alu_function(funct3, instr(30), false);
        c.reg_write := '1';
      when op_alu_imm =>
        c.alu_fn := alu_function(funct3, instr(30), true);
        c.reg_write := '1';
        c.uses_imm := '1';
      when op_load =>
        c.reg_write := '1';
        c.mem_read := '1';
        c.uses_imm := '1';
      when op_store =>
        c.mem_write := '1';
        c.uses_imm := '1';
      when op_branch =>
        c.alu_fn := fn_sub;
      when op_jal | op_lui =>
        c.reg_write := '1';
        c.uses_imm := '1';
      when op_system | op_illegal =>
        null;
    end case;
    if and rd = '0' and (c.reg_write ?= '1') = '1' then
      c.reg_write := c.reg_write and (or rd);
    end if;
    ctrl <= c;
  end process decode;

  immediate : process (all) is
  begin
    case classify(opcode) is
      when op_store =>
        imm <= sign_extend(instr(31 downto 25) & instr(11 downto 7), XLEN);
      when op_branch =>
        imm <= sign_extend(instr(31) & instr(7) & instr(30 downto 25) & instr(11 downto 8) & '0', XLEN);
      when op_lui =>
        imm <= sign_extend(instr(31 downto 12) & x"000", XLEN);
      when op_jal =>
        imm <= sign_extend(instr(31) & instr(19 downto 12) & instr(20) & instr(30 downto 21) & '0', XLEN);
      when others =>
        imm <= sign_extend(instr(31 downto 20), XLEN);
    end case;
  end process immediate;

  track : process (clk) is
  begin
    if rising_edge(clk) then
      if stall then
        last_write <= '0';
      else
        last_rd <= rd;
        last_write <= ctrl.reg_write;
      end if;
    end if;
  end process track;
end architecture rtl;
