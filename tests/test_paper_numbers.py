"""测试公开结果与论文表格数值一致。"""

from scripts.check_paper_numbers import main


def test_paper_numbers_match() -> None:
    """论文表格数值应能从公开结果中复核。"""
    assert main() == 0

