# 🚀 Katalon API Automation - Books API  
**Author:** Muhammad Soni  

---

## 📖 Overview  
Project ini merupakan automation testing API menggunakan Katalon Studio untuk menguji endpoint **Books API** dengan skenario CRUD (Create, Read, Update, Delete).  

Testing dilakukan dengan parameter dinamis menggunakan Global Variable dan validasi response API.

---

## 🌐 Base URL  ${GlobalVariable.baseUrl}/api/v1/Books


---

## 🛠 Tech Stack  
- Katalon Studio  
- Groovy  
- REST API Testing  
- JSON  

---

## 📂 Project Structure  

### Test Cases / Scenario
- `TC001_GET Books` → Ambil semua data buku  
- `TC002_GET id Books` → Ambil data berdasarkan ID  
- `TC003_POST Books` → Create data buku baru  
- `TC004_PUT Books` → Update data buku  
- `TC005_DELETE Books` → Hapus data buku  

### Object Repository / Books
- GET Books  
- GET id Books  
- POST Books  
- PUT Books  
- DELETE Books  

---

## 🧪 Request Body (POST / PUT)

```json
{
  "title": "${title}",
  "description": "${description}",
  "pageCount": "${pageCount}",
  "excerpt": "${excerpt}",
  "publishDate": "${publishDate}"
}


---

SEKIAN DAN TERIMA KASIH
