<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>PUT Books</name>
   <tag></tag>
   <elementGuidId>f82bc8a9-b23c-45ce-bf30-34d88049babb</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;id\&quot;: \&quot;${id}\&quot;,\n  \&quot;title\&quot;: \&quot;${title}\&quot;,\n  \&quot;description\&quot;: \&quot;${description}\&quot;,\n  \&quot;pageCount\&quot;: \&quot;${pageCount}\&quot;,\n  \&quot;excerpt\&quot;: \&quot;${excerpt}\&quot;,\n  \&quot;publishDate\&quot;: \&quot;${publishDate}\&quot;\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>1d45f9c1-c7b6-4e3a-9f40-4616d40c6ef5</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.4.3</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>PUT</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/api/v1/Books/${id}</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'317'</defaultValue>
      <description></description>
      <id>a358006b-4644-4239-9f20-2d1c0836d4e9</id>
      <masked>false</masked>
      <name>id</name>
   </variables>
   <variables>
      <defaultValue>'Buku Belajar'</defaultValue>
      <description></description>
      <id>1ed58f06-a111-4d28-91c4-0feb14699899</id>
      <masked>false</masked>
      <name>title</name>
   </variables>
   <variables>
      <defaultValue>'Buku Sekolah'</defaultValue>
      <description></description>
      <id>47b65e4a-f2b3-41a5-a13a-c38d1c80cb0d</id>
      <masked>false</masked>
      <name>description</name>
   </variables>
   <variables>
      <defaultValue>'5'</defaultValue>
      <description></description>
      <id>91f96854-5d71-4576-8284-c534619aab9c</id>
      <masked>false</masked>
      <name>pageCount</name>
   </variables>
   <variables>
      <defaultValue>'Belajar Membaca'</defaultValue>
      <description></description>
      <id>fed6ca99-fbe9-4a6c-a6bb-a22fb29cbc4b</id>
      <masked>false</masked>
      <name>excerpt</name>
   </variables>
   <variables>
      <defaultValue>'2026-04-22T08:38:21.988Z'</defaultValue>
      <description></description>
      <id>76bddbb0-c1f0-4c88-94d8-2722438c80fb</id>
      <masked>false</masked>
      <name>publishDate</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()


WS.verifyResponseStatusCode(response, 200)

assertThat(response.getStatusCode()).isEqualTo(200)
WS.verifyElementPropertyValue(response, 'id', 317)
WS.verifyElementPropertyValue(response, 'title', &quot;Buku Belajar&quot;)
WS.verifyElementPropertyValue(response, 'description', &quot;Buku Sekolah&quot;)</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
