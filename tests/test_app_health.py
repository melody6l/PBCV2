import unittest
from io import BytesIO

import openpyxl

from app import app


class AppHealthTests(unittest.TestCase):
    def test_health_endpoint_is_available_for_desktop_shell(self):
        with app.test_client() as client:
            response = client.get("/api/health")

        self.assertEqual(response.status_code, 200)
        self.assertEqual(response.get_json(), {"status": "ok"})

    def test_blank_checklist_template_has_importable_structure(self):
        with app.test_client() as client:
            response = client.get("/api/download-blank-checklist")

        self.assertEqual(response.status_code, 200)
        self.assertIn(
            "PBC%E9%9C%80%E6%B1%82%E6%B8%85%E5%8D%95_%E7%A9%BA%E7%99%BD%E6%A8%A1%E6%9D%BF.xlsx",
            response.headers["Content-Disposition"],
        )

        workbook = openpyxl.load_workbook(BytesIO(response.data))
        self.assertEqual(workbook.sheetnames, ["核对工作台", "公司名称"])
        self.assertEqual(
            [cell.value for cell in workbook["核对工作台"][1]][:4],
            ["序号", "科目", "所需PBC", "需求资料"],
        )
        self.assertEqual(
            [cell.value for cell in workbook["公司名称"][1]],
            ["公司全称", "简称"],
        )
        workbook.close()


if __name__ == "__main__":
    unittest.main()
