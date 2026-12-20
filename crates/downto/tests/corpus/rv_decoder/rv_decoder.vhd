-- RV32I instruction decoder. The operation is found with a matching case
-- statement over the whole instruction word; the immediate is assembled
-- according to the format given by the operation table.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library rv_lib;
use rv_lib.rv_types_pkg.all;

entity rv_decoder is
  generic (
    REGISTERED : boolean := false
  );
  port (
    clk       : in  std_ulogic;
    instr     : in  instr_word_t;
    valid_in  : in  std_ulogic;
    decoded   : out decoded_t;
    valid_out : out std_ulogic
  );
end entity rv_decoder;

architecture rtl of rv_decoder is
  function decode_op(i : instr_word_t) return rv_op_t is
  begin
    case? i is
      when b"-------_-----_-----_---_-----_0110111" => return op_lui;
      when b"-------_-----_-----_---_-----_0010111" => return op_auipc;
      when b"-------_-----_-----_---_-----_1101111" => return op_jal;
      when b"-------_-----_-----_000_-----_1100111" => return op_jalr;
      when b"-------_-----_-----_000_-----_1100011" => return op_beq;
      when b"-------_-----_-----_001_-----_1100011" => return op_bne;
      when b"-------_-----_-----_100_-----_1100011" => return op_blt;
      when b"-------_-----_-----_101_-----_1100011" => return op_bge;
      when b"-------_-----_-----_110_-----_1100011" => return op_bltu;
      when b"-------_-----_-----_111_-----_1100011" => return op_bgeu;
      when b"-------_-----_-----_000_-----_0000011" => return op_lb;
      when b"-------_-----_-----_001_-----_0000011" => return op_lh;
      when b"-------_-----_-----_010_-----_0000011" => return op_lw;
      when b"-------_-----_-----_100_-----_0000011" => return op_lbu;
      when b"-------_-----_-----_101_-----_0000011" => return op_lhu;
      when b"-------_-----_-----_000_-----_0100011" => return op_sb;
      when b"-------_-----_-----_001_-----_0100011" => return op_sh;
      when b"-------_-----_-----_010_-----_0100011" => return op_sw;
      when b"-------_-----_-----_000_-----_0010011" => return op_addi;
      when b"-------_-----_-----_010_-----_0010011" => return op_slti;
      when b"-------_-----_-----_011_-----_0010011" => return op_sltiu;
      when b"-------_-----_-----_100_-----_0010011" => return op_xori;
      when b"-------_-----_-----_110_-----_0010011" => return op_ori;
      when b"-------_-----_-----_111_-----_0010011" => return op_andi;
      when b"0000000_-----_-----_001_-----_0010011" => return op_slli;
      when b"0000000_-----_-----_101_-----_0010011" => return op_srli;
      when b"0100000_-----_-----_101_-----_0010011" => return op_srai;
      when b"0000000_-----_-----_000_-----_0110011" => return op_add;
      when b"0100000_-----_-----_000_-----_0110011" => return op_sub;
      when b"0000000_-----_-----_001_-----_0110011" => return op_sll;
      when b"0000000_-----_-----_010_-----_0110011" => return op_slt;
      when b"0000000_-----_-----_011_-----_0110011" => return op_sltu;
      when b"0000000_-----_-----_100_-----_0110011" => return op_xor;
      when b"0000000_-----_-----_101_-----_0110011" => return op_srl;
      when b"0100000_-----_-----_101_-----_0110011" => return op_sra;
      when b"0000000_-----_-----_110_-----_0110011" => return op_or;
      when b"0000000_-----_-----_111_-----_0110011" => return op_and;
      when b"-------_-----_-----_000_-----_0001111" => return op_fence;
      when b"000000000000_00000_000_00000_1110011"  => return op_ecall;
      when b"000000000001_00000_000_00000_1110011"  => return op_ebreak;
      when others => return op_illegal;
    end case?;
  end function decode_op;

  function immediate(op : rv_op_t; f : format_t; i : instr_word_t) return signed is
    variable imm : signed(31 downto 0) := (others => '0');
  begin
    case f is
      when fmt_i =>
        if is_shift_imm(op) then
          imm := resize(signed('0' & i(24 downto 20)), 32);
        else
          imm := resize(signed(i(31 downto 20)), 32);
        end if;
      when fmt_s =>
        imm := resize(signed(i(31 downto 25) & i(11 downto 7)), 32);
      when fmt_b =>
        imm := resize(signed(i(31) & i(7) & i(30 downto 25) & i(11 downto 8) & '0'), 32);
      when fmt_u =>
        imm := signed(i(31 downto 12) & x"000");
      when fmt_j =>
        imm := resize(signed(i(31) & i(19 downto 12) & i(20) & i(30 downto 21) & '0'), 32);
      when fmt_r | fmt_none =>
        null;
    end case;
    return imm;
  end function immediate;

  function decode(i : instr_word_t) return decoded_t is
    variable d : decoded_t;
  begin
    d.op       := decode_op(i);
    d.info     := OP_INFO(d.op);
    d.rd       := to_integer(unsigned(i(11 downto 7)));
    d.rs1      := to_integer(unsigned(i(19 downto 15)));
    d.rs2      := to_integer(unsigned(i(24 downto 20)));
    d.imm      := immediate(d.op, d.info.format, i);
    d.uses_rs1 := uses_rs1(d.info.format) and d.op /= op_fence;
    d.uses_rs2 := uses_rs2(d.info.format);
    return d;
  end function decode;

  signal comb : decoded_t := NOP_DECODED;
begin
  comb <= decode(instr);

  pipelined : if REGISTERED generate
    stage : process (clk) is
    begin
      if rising_edge(clk) then
        decoded   <= comb;
        valid_out <= valid_in;
      end if;
    end process stage;
  else generate
    decoded   <= comb;
    valid_out <= valid_in;
  end generate pipelined;
end architecture rtl;
