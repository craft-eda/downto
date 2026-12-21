library ieee;
use ieee.std_logic_1164.all;
library isa;
use isa.isa_pkg.all;
use std.env.finish;

entity decoder_tb is
  generic (XLEN : positive := 32);
end entity decoder_tb;

architecture sim of decoder_tb is
  type program_t is array (natural range <>) of std_ulogic_vector(31 downto 0);
  type classes_t is array (natural range <>) of op_class_t;

  constant PROGRAM : program_t := (
    x"00500093",  -- addi x1, x0, 5
    x"40208133",  -- sub  x2, x1, x2
    x"0000A183",  -- lw   x3, 0(x1)
    x"0030A223",  -- sw   x3, 4(x1)
    x"FE208EE3",  -- beq  x1, x2, -4
    x"123452B7",  -- lui  x5, 0x12345
    x"0080006F",  -- jal  x0, 8
    x"00000073",  -- ecall
    x"FFFFFFFF");
  constant EXPECTED : classes_t := (
    op_alu_imm, op_alu, op_load, op_store, op_branch, op_lui, op_jal, op_system, op_illegal);

  signal clk        : std_ulogic := '0';
  signal stall      : std_ulogic := '0';
  signal instr      : std_ulogic_vector(31 downto 0) := (others => '0');
  signal ctrl       : ctrl_t;
  signal imm        : std_ulogic_vector(XLEN - 1 downto 0);
  signal rd_is_zero : std_ulogic;
  signal hazard     : std_ulogic;
  signal parity_err : std_ulogic;
  signal running    : std_ulogic := '1';
begin
  assert PROGRAM'length = EXPECTED'length severity failure;
  assert is_compressed("01") and not is_compressed("11") severity failure;

  clk <= not clk after 5 ns when running;

  dut : entity work.decoder
    generic map (XLEN => XLEN)
    port map (clk, stall, instr, ctrl, imm, rd_is_zero, hazard, parity_err);

  drive : process is
    variable pc : natural := 0;
  begin
    while running loop
      instr <= PROGRAM(pc);
      wait until falling_edge(clk);
      assert ctrl.class = EXPECTED(pc)
        report "instruction " & integer'image(pc) & " decoded as " & op_class_t'image(ctrl.class)
        severity error;
      if ctrl.class = op_alu then
        assert ctrl.alu_fn = fn_sub and hazard = '1' severity error;
      end if;
      assert (ctrl.mem_read = '1') = (ctrl.class = op_load)
        report "instruction " & integer'image(pc) & " has mem_read "
               & std_ulogic'image(ctrl.mem_read) severity error;
      if ctrl.class = op_branch then
        assert ctrl.alu_fn = fn_sub
          report "branch compares with " & alu_fn_t'image(ctrl.alu_fn) severity error;
      end if;
      if ctrl.class = op_jal then
        assert rd_is_zero and not ctrl.reg_write severity error;
      end if;
      assert (imm(XLEN - 1) ?= imm(31)) = '1' severity error;
      pc := pc + 1;
      if pc = PROGRAM'length then
        running <= '0';
      end if;
      wait until rising_edge(clk);
    end loop;
    wait for 10 ns;
    report "matching_decoder: PASS";
    finish;
  end process drive;
end architecture sim;
