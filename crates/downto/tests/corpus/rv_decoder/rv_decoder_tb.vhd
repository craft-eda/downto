-- Assembles every legal RV32I operation with pseudo-random operands, feeds
-- it through the decoder and checks operation, registers and immediate.
-- A few reserved encodings must decode as illegal.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library rv_lib;
use rv_lib.rv_types_pkg.all;
use work.rv_asm_pkg.all;

entity rv_decoder_tb is
  generic (
    TRIALS     : positive := 8;
    REGISTERED : boolean  := false
  );
end entity rv_decoder_tb;

architecture sim of rv_decoder_tb is
  signal clk       : std_ulogic := '0';
  signal instr     : instr_word_t := (others => '0');
  signal valid_in  : std_ulogic := '0';
  signal decoded   : decoded_t;
  signal valid_out : std_ulogic;
  signal done      : boolean := false;

  type word_list is array (positive range <>) of instr_word_t;
  constant RESERVED : word_list := (
    x"00000000", x"FFFFFFFF",
    b"0000001_00010_00001_000_00011_0110011",  -- MUL
    b"0100000_00010_00001_001_00011_0110011",  -- bad funct7
    b"0000000_00010_00001_011_00011_0000011",  -- LD on RV32
    b"0000000_00000_00000_010_00000_1110011"); -- CSR

  procedure next_rand(variable state : inout unsigned(31 downto 0);
                      variable value : out natural;
                      constant bound : in positive := 2 ** 30) is
    variable s : unsigned(31 downto 0) := state;
  begin
    s := s xor shift_left(s, 13);
    s := s xor shift_right(s, 17);
    s := s xor shift_left(s, 5);
    state := s;
    value := to_integer(s(29 downto 0)) mod bound;
  end procedure next_rand;

  procedure apply(signal   word  : out instr_word_t;
                  signal   valid : out std_ulogic;
                  constant value : in  instr_word_t) is
  begin
    word  <= value;
    valid <= '1';
    wait until rising_edge(clk);
    if REGISTERED then
      wait until rising_edge(clk);
    end if;
    wait for 1 ns;
  end procedure apply;
begin
  clk <= not clk after 5 ns when not done else '0';

  dut : entity rv_lib.rv_decoder
    generic map (REGISTERED => REGISTERED)
    port map (clk => clk, instr => instr, valid_in => valid_in, decoded => decoded,
              valid_out => valid_out);

  stimulus : process is
    variable state   : unsigned(31 downto 0) := x"2545F491";
    variable rd, rs1 : natural;
    variable rs2     : natural;
    variable raw     : natural;
    variable imm     : integer;
    variable word    : instr_word_t;
    variable checked : natural := 0;
    variable info    : op_info_t;
  begin
    wait until rising_edge(clk);
    ops : for op in legal_op_t loop
      info := OP_INFO(op);
      trial_loop : for t in 1 to TRIALS loop
        next_rand(state, rd, 32);
        next_rand(state, rs1, 32);
        next_rand(state, rs2, 32);
        next_rand(state, raw);
        imm := legal_imm(op, raw);
        -- System operations carry no operands; one trial each suffices.
        if info.unit = unit_system then
          next ops when t > 1;
          rd := 0;
          rs1 := 0;
          rs2 := 0;
        end if;
        word := assemble(op, rd => rd, rs1 => rs1, rs2 => rs2, imm => imm);
        apply(instr, valid_in, word);
        assert valid_out = '1' severity failure;
        assert decoded.op = op
          report rv_op_t'image(op) & " decoded as " & rv_op_t'image(decoded.op)
          severity failure;
        assert decoded.info = info severity failure;
        if info.writes_rd then
          assert decoded.rd = rd report "rd of " & rv_op_t'image(op) severity failure;
        end if;
        if decoded.uses_rs1 then
          assert decoded.rs1 = rs1 report "rs1 of " & rv_op_t'image(op) severity failure;
        end if;
        if decoded.uses_rs2 then
          assert decoded.rs2 = rs2 report "rs2 of " & rv_op_t'image(op) severity failure;
        end if;
        if info.format /= fmt_r and info.format /= fmt_none then
          assert to_integer(decoded.imm) = imm
            report "imm of " & rv_op_t'image(op) & ": "
              & integer'image(to_integer(decoded.imm)) & " /= " & integer'image(imm)
            severity failure;
        end if;
        checked := checked + 1;
      end loop trial_loop;
    end loop ops;

    for k in RESERVED'range loop
      apply(instr, valid_in, RESERVED(k));
      assert decoded.op = op_illegal
        report "reserved word " & integer'image(k) & " decoded as "
          & rv_op_t'image(decoded.op)
        severity failure;
      assert decoded.info.unit = unit_illegal severity failure;
    end loop;

    assert rv_op_t'succ(op_lui) = op_auipc severity failure;
    assert rv_op_t'pred(op_illegal) = op_ebreak severity failure;
    assert legal_op_t'high = op_ebreak and branch_op_t'low = op_beq severity failure;
    assert load_op_t'pos(op_lw) - load_op_t'pos(load_op_t'low) = 2 severity failure;
    assert store_op_t'rightof(op_sb) = op_sh severity failure;
    assert rv_op_t'value("op_xori") = op_xori severity failure;
    report "rv_decoder: checked " & integer'image(checked) & " instructions";
    report "rv_decoder: PASS";
    done <= true;
    wait for 10 ns;
    std.env.finish;
  end process stimulus;
end architecture sim;
