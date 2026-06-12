# StudentScore Manager

## Project Title
StudentScore Manager

## Project Description
StudentScore Manager is a decentralized smart contract platform for managing student grades. Built on Soroban (Stellar blockchain), the project enables secure storage, updates, and queries of student scores in a transparent and tamper-proof way, eliminating reliance on centralized systems.

## Project Vision
The vision of StudentScore Manager is to provide schools and educational institutions with a transparent, fraud-resistant, and auditable solution for grade management. By storing data on the blockchain, unauthorized modifications are prevented, fostering trust among students, teachers, and administrators.

## Key Features
- **Student Grade Management:** Add, update, and query grades by student ID.
- **Decentralized Storage:** Grades are recorded directly on the Stellar blockchain.
- **Transparency & Auditability:** Every change is logged and can be verified.
- **Access Control:** Only teachers/admins can update grades, while students can query their own.
- **Scalability:** Extendable to support multiple subjects and semesters.

## Usage Instructions
1. **Deploy Contract:** Deploy the smart contract on Soroban.
2. **Initialize Data:** Call the `init` function to set up the grade storage map.
3. **Add/Update Grades:** Use `set_score(student_id, score)` to record or update grades.
4. **Query Grades:** Use `get_score(student_id)` to retrieve a student’s grade.
5. **Access Control:** Integrate role-based logic to ensure only authorized users can update grades.

## Future Scope
- **Multi-Subject Management:** Store grades per subject instead of a single overall score.
- **Decentralized Identity Integration:** Link with DID systems for student verification.
- **User Dashboard:** Build web/app interfaces for students and teachers.
- **Data Analytics:** Integrate AI for performance analysis and insights.
- **Integration with Academic Systems:** Connect with existing school management platforms.

## Technology Stack
- Rust and Soroban SDK for smart contract development.
- Stellar blockchain for decentralized and immutable data storage.
- Cryptographic signing for data integrity and security.

## Contribution
Blockchain developers and education technology experts are encouraged to contribute. Fork the repository and submit pull requests to help improve the project.

## License
This project is licensed under the MIT License.

### Contract Detail
ID: CBTGBJ2R52IKRYH42YIWEXYRA333OOO62CQKP3CK2KEF4GG2R4TX6UGX