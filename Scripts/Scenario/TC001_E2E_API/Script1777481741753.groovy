import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import static com.kms.katalon.core.testobject.ObjectRepository.findWindowsObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.cucumber.keyword.CucumberBuiltinKeywords as CucumberKW
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testng.keyword.TestNGBuiltinKeywords as TestNGKW
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import com.kms.katalon.core.windows.keyword.WindowsBuiltinKeywords as Windows
import internal.GlobalVariable as GlobalVariable
import org.openqa.selenium.Keys as Keys

WebUI.callTestCase(findTestCase('TC001_GET Books'), [:], FailureHandling.STOP_ON_FAILURE)

WebUI.callTestCase(findTestCase('TC002_GET id Books'), [('id') : '17', ('title') : 'Book 17', ('description') : 'Lorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\n'
        , ('pageCount') : '1700', ('excerpt') : 'Lorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\nLorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\nLorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\nLorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\nLorem lorem lorem. Lorem lorem lorem. Lorem lorem lorem.\n'
        , ('publishDate') : '2026-04-05T07:53:44.7599425+00:00'], FailureHandling.STOP_ON_FAILURE)

WebUI.callTestCase(findTestCase('TC003_POST Books'), [('id') : '0', ('title') : 'Buku Belajar', ('description') : 'Buku Sekolah'
        , ('pageCount') : '5', ('excerpt') : 'Belajar Membaca', ('publishDate') : '2026-04-17T02:30:25.399Z'], FailureHandling.STOP_ON_FAILURE)

WebUI.callTestCase(findTestCase('TC004_PUT Books'), [('id') : '317', ('title') : 'Buku Belajar', ('description') : 'Buku Sekolah'
        , ('pageCount') : '5', ('excerpt') : 'Belajar Membaca', ('publishDate') : '2026-04-22T08:38:21.988Z'], FailureHandling.STOP_ON_FAILURE)

WebUI.callTestCase(findTestCase('TC005_DELETE Books'), [('id') : '317'], FailureHandling.STOP_ON_FAILURE)

